use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rmcp::ServiceExt;
use rmcp::model::JsonObject;
use rusqlite::Connection;
use serde_json::{Value, json};
use taskflow_core::{EntornoId, ProyectoId, Workspace};
use taskflow_ops::{ErrorCode, OpError};
use taskflow_store::{
    BACKUPS_DIR, UiPrefs, acquire_instance_lock, instance_lock_path, load, obriva_db_path, save,
};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use crate::tools::{self, ObrivaServer};
use crate::{is_allowed_by, route};

/// A data folder of its own, removed at the end. Never `%APPDATA%`.
struct Root(PathBuf);

impl Root {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("obriva-mcp-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("Obriva")).unwrap();
        Self(root)
    }

    /// Access on, and space 1 "Work" with project 1 "Home" and task 1 "Milk".
    fn with_data(name: &str) -> Self {
        let root = Self::new(name);
        root.allow(true);
        let mut ws = Workspace::new();
        let space = ws.create_entorno("Work").unwrap();
        let project = ws.create_proyecto(space, "Home").unwrap();
        ws.create_tarea(project, "Milk").unwrap();
        save(&root.db(), &ws, &prefs()).unwrap();
        root
    }

    fn allow(&self, on: bool) {
        let settings = json!({ "language": "es", "mcp_access": on }).to_string();
        fs::write(self.0.join("Obriva").join("settings.json"), settings).unwrap();
    }

    fn db(&self) -> PathBuf {
        obriva_db_path(&self.0)
    }

    fn call(&self, tool: &str, arguments: Value) -> Result<Value, OpError> {
        let Value::Object(arguments) = arguments else {
            panic!("arguments must be an object");
        };
        let operation = tools::parse(tool, Some(arguments))?;
        route::call(&self.0, &operation, Duration::ZERO)
    }

    fn error(&self, tool: &str, arguments: Value) -> ErrorCode {
        self.call(tool, arguments).unwrap_err().code
    }

    fn backups(&self) -> Vec<PathBuf> {
        fs::read_dir(self.0.join("Obriva").join(BACKUPS_DIR))
            .map(|entries| entries.map(|entry| entry.unwrap().path()).collect())
            .unwrap_or_default()
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn prefs() -> UiPrefs {
    UiPrefs {
        selected_entorno: Some(EntornoId::new(1)),
        selected_proyecto: Some(ProyectoId::new(1)),
        sidebar_position: "Right".to_owned(),
        sidebar_expanded: false,
        sidebar_size: 312.0,
        task_reminder_date: Some("2026-12-29".to_owned()),
        last_reminder_check: Some(29_000_000),
        tray_hint_shown: true,
    }
}

fn titles(db: &Path) -> Vec<String> {
    load(db)
        .unwrap()
        .workspace
        .tareas()
        .iter()
        .map(|task| task.title().to_owned())
        .collect()
}

#[test]
fn access_is_off_unless_the_settings_say_true() {
    assert!(is_allowed_by(r#"{ "mcp_access": true }"#));
    assert!(is_allowed_by("\u{feff}{ \"mcp_access\": true }"));
    for settings in [
        "",
        "{not json",
        "{}",
        "[]",
        r#"{ "mcp_access": false }"#,
        r#"{ "mcp_access": "true" }"#,
        r#"{ "mcp_access": 1 }"#,
    ] {
        assert!(!is_allowed_by(settings), "{settings}");
    }
}

#[test]
fn without_access_nothing_is_read_or_created() {
    let root = Root::new("off");
    assert_eq!(root.error("get_overview", json!({})), ErrorCode::AccessOff);
    root.allow(false);
    assert_eq!(
        root.error("create_space", json!({ "name": "Work" })),
        ErrorCode::AccessOff
    );
    assert!(!root.db().exists());
    assert!(!instance_lock_path(&root.0).exists());
}

#[test]
fn changes_are_saved_with_the_same_preferences() {
    let root = Root::with_data("save");
    root.call("create_task", json!({ "project_id": 1, "title": "Pan ñ" }))
        .unwrap();

    assert_eq!(titles(&root.db()), ["Milk", "Pan ñ"]);
    assert_eq!(load(&root.db()).unwrap().prefs, prefs());
    assert!(root.backups().is_empty());
    // The lock is not kept between calls, so Obriva can open.
    acquire_instance_lock(&root.0).unwrap();
}

#[test]
fn queries_and_rejected_changes_do_not_write() {
    let root = Root::with_data("read");
    let before = fs::read(root.db()).unwrap();

    let overview = root.call("get_overview", json!({})).unwrap();
    assert!(overview.to_string().contains("Home"));
    assert_eq!(
        root.error("create_task", json!({ "project_id": 1, "title": " " })),
        ErrorCode::Invalid
    );
    assert_eq!(
        root.error("delete_task", json!({ "task_id": 9 })),
        ErrorCode::NotFound
    );

    assert_eq!(fs::read(root.db()).unwrap(), before);
    assert!(root.backups().is_empty());
}

#[test]
fn a_running_obriva_is_not_overwritten() {
    let root = Root::with_data("busy");
    let lock = acquire_instance_lock(&root.0).unwrap();
    assert_eq!(
        root.error("delete_task", json!({ "task_id": 1 })),
        ErrorCode::AppBusy
    );
    assert_eq!(titles(&root.db()), ["Milk"]);

    // It is answered once Obriva has finished closing.
    let closing = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(250));
        drop(lock);
    });
    let operation = tools::parse("get_overview", None).unwrap();
    route::call(&root.0, &operation, Duration::from_secs(10)).unwrap();
    closing.join().unwrap();
}

/// Stands in for the open app: answers one request, or drops it.
#[cfg(windows)]
fn fake_app(
    root: &Root,
    answer: Option<Value>,
) -> std::thread::JoinHandle<taskflow_ops::Operation> {
    use futures::StreamExt;

    let path = root.0.clone();
    let (ready, listening) = std::sync::mpsc::channel();
    let app = std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let mut requests = crate::channel::serve(&path);
            // Polling once opens the pipe.
            assert!(futures::FutureExt::now_or_never(requests.next()).is_none());
            ready.send(()).unwrap();
            let incoming = requests.next().await.unwrap();
            if let Some(answer) = answer {
                incoming.reply.send(Ok(answer));
            }
            drop(incoming.reply);
            // Keeps the connection going until the answer is delivered.
            let _ = tokio::time::timeout(Duration::from_millis(300), requests.next()).await;
            incoming.operation
        })
    });
    listening.recv().unwrap();
    app
}

#[cfg(windows)]
#[test]
fn an_open_obriva_answers_through_the_channel() {
    let root = Root::with_data("open");
    let _lock = acquire_instance_lock(&root.0).unwrap();
    let app = fake_app(&root, Some(json!({ "from": "app" })));

    assert_eq!(
        root.call("get_overview", json!({})).unwrap(),
        json!({ "from": "app" })
    );
    assert_eq!(app.join().unwrap(), taskflow_ops::Operation::GetOverview);
}

#[cfg(windows)]
#[test]
fn a_change_without_an_answer_is_not_repeated() {
    // Nobody holds the lock, so a retry would write to the database.
    let root = Root::with_data("lost");
    let app = fake_app(&root, None);
    let operation = tools::parse(
        "create_task",
        json!({ "project_id": 1, "title": "Bread" })
            .as_object()
            .cloned(),
    )
    .unwrap();

    let error = route::call(&root.0, &operation, Duration::from_secs(5)).unwrap_err();
    assert_eq!(error.code, ErrorCode::OutcomeUnknown);
    assert_eq!(app.join().unwrap(), operation);
    assert_eq!(titles(&root.db()), ["Milk"]);
}

#[test]
fn deleting_a_task_backs_it_up_first() {
    let root = Root::with_data("delete");
    root.call("delete_task", json!({ "task_id": 1 })).unwrap();

    assert!(titles(&root.db()).is_empty());
    let backups = root.backups();
    assert_eq!(backups.len(), 1);
    let name = backups[0].file_name().unwrap().to_string_lossy();
    assert!(name.starts_with("obriva-pre-delete-"), "{name}");
    assert!(fs::read_to_string(&backups[0]).unwrap().contains("Milk"));
}

#[test]
fn nothing_is_deleted_when_the_backup_fails() {
    let root = Root::with_data("backup-fails");
    let blocked = root.0.join("Obriva").join(BACKUPS_DIR);
    fs::write(&blocked, "a file where the folder should be").unwrap();

    assert_eq!(
        root.error("delete_task", json!({ "task_id": 1 })),
        ErrorCode::BackupFailed
    );
    assert_eq!(titles(&root.db()), ["Milk"]);
}

#[test]
fn deleting_a_space_needs_the_code_of_the_summary() {
    let root = Root::with_data("confirm");
    let pending = root.call("delete_space", json!({ "space_id": 1 })).unwrap();
    assert_eq!(pending["confirmation_required"], true);
    assert!(pending.get("unreadable_appointments").is_none());
    assert_eq!(titles(&root.db()), ["Milk"]);
    assert!(root.backups().is_empty());

    root.call(
        "delete_space",
        json!({ "space_id": 1, "confirmation": pending["confirmation"] }),
    )
    .unwrap();
    assert!(load(&root.db()).unwrap().workspace.entornos().is_empty());
    assert_eq!(root.backups().len(), 1);
}

#[test]
fn unreadable_appointments_are_kept_and_announced() {
    let root = Root::with_data("unreadable");
    let connection = Connection::open(root.db()).unwrap();
    connection
        .execute(
            "INSERT INTO citas (id, entorno_id, title, date, start_time, end_time, location, notes, color)
             VALUES (1, 1, 'Dentist', 'tomorrow', '09:00', '10:00', '', 'Bring papers', 'blue')",
            [],
        )
        .unwrap();

    root.call("create_task", json!({ "project_id": 1, "title": "Bread" }))
        .unwrap();
    let notes: String = connection
        .query_row("SELECT notes FROM citas", [], |row| row.get(0))
        .unwrap();
    assert_eq!(notes, "Bring papers");

    let pending = root.call("delete_space", json!({ "space_id": 1 })).unwrap();
    assert_eq!(pending["unreadable_appointments"]["count_in_all_spaces"], 1);
}

#[test]
fn newer_and_corrupt_databases_are_left_alone() {
    let root = Root::with_data("newer");
    Connection::open(root.db())
        .unwrap()
        .execute_batch("PRAGMA user_version = 999;")
        .unwrap();
    let newer = fs::read(root.db()).unwrap();
    let change = json!({ "name": "Other" });
    assert_eq!(
        root.error("create_space", change.clone()),
        ErrorCode::DataUnavailable
    );
    assert_eq!(fs::read(root.db()).unwrap(), newer);

    fs::write(root.db(), "this is not a database, only some text").unwrap();
    let corrupt = fs::read(root.db()).unwrap();
    assert_eq!(
        root.error("create_space", change),
        ErrorCode::DataUnavailable
    );
    assert_eq!(fs::read(root.db()).unwrap(), corrupt);
}

#[test]
fn publishes_the_25_tools_of_the_design() {
    let tools = tools::list();
    let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_ref()).collect();
    assert_eq!(
        names,
        [
            "get_overview",
            "list_tasks",
            "get_task",
            "list_appointments",
            "search",
            "create_space",
            "update_space",
            "delete_space",
            "create_project",
            "update_project",
            "delete_project",
            "create_column",
            "update_column",
            "delete_column",
            "create_task",
            "update_task",
            "complete_task",
            "move_task",
            "delete_task",
            "add_subtask",
            "update_subtask",
            "delete_subtask",
            "create_appointment",
            "update_appointment",
            "delete_appointment",
        ]
    );
}

/// Calls every tool with only what its schema requires, so a name, a schema or
/// a hint that does not match its operation fails here.
#[test]
fn schemas_and_hints_match_the_operations() {
    for tool in tools::list() {
        let schema = &tool.input_schema;
        assert_eq!(schema["type"], "object", "{}", tool.name);
        let mut arguments = JsonObject::new();
        for field in schema
            .get("required")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let field = field.as_str().unwrap();
            let sample = match schema["properties"][field]["type"].as_str() {
                Some("integer") => json!(1),
                Some("string") => json!("text"),
                other => panic!("{}: {field} is {other:?}", tool.name),
            };
            arguments.insert(field.to_owned(), sample);
        }
        let operation = tools::parse(&tool.name, Some(arguments))
            .unwrap_or_else(|error| panic!("{}: {error}", tool.name));
        let hints = tool.annotations.unwrap();
        assert_eq!(hints.read_only_hint, Some(operation.reads()));
        assert_eq!(hints.destructive_hint, Some(operation.deletes()));
        assert_eq!(hints.open_world_hint, Some(false));
    }
}

#[test]
fn speaks_the_protocol_from_start_to_end() {
    let root = Root::with_data("protocol");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let (client, server) = tokio::io::duplex(1 << 20);
        let data_root = root.0.clone();
        let server = tokio::spawn(async move {
            let running = ObrivaServer::new(data_root)
                .serve(tokio::io::split(server))
                .await
                .unwrap();
            running.waiting().await.unwrap();
        });
        let (reader, mut writer) = tokio::io::split(client);
        let mut lines = BufReader::new(reader).lines();
        let mut ask = async |id: u64, method: &str, params: Value| -> Value {
            let request = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
            writer
                .write_all(format!("{request}\n").as_bytes())
                .await
                .unwrap();
            if method == "initialize" {
                writer
                    .write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n")
                    .await
                    .unwrap();
            }
            let answer = lines.next_line().await.unwrap().unwrap();
            let answer: Value = serde_json::from_str(&answer).unwrap();
            assert_eq!(answer["id"], id);
            answer
        };

        let hello = ask(
            1,
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "0" },
            }),
        )
        .await;
        assert_eq!(hello["result"]["serverInfo"]["name"], "obriva");
        assert!(hello["result"]["instructions"].is_string());

        let listed = ask(2, "tools/list", json!({})).await;
        assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 25);

        let created = ask(
            3,
            "tools/call",
            json!({
                "name": "create_task",
                "arguments": { "project_id": 1, "title": "Reunión" },
            }),
        )
        .await;
        assert_eq!(created["result"]["isError"], false, "{created}");
        assert!(created["result"]["structuredContent"].is_object());

        // The assistant must be able to read what it did wrong.
        let typo = ask(
            4,
            "tools/call",
            json!({ "name": "get_task", "arguments": { "task": 1 } }),
        )
        .await;
        assert_eq!(typo["result"]["isError"], true, "{typo}");
        assert_eq!(typo["result"]["structuredContent"]["code"], "invalid");
        assert!(typo.to_string().contains("task_id"), "{typo}");

        let unknown = ask(5, "tools/call", json!({ "name": "format_disk" })).await;
        assert!(unknown["error"].is_object(), "{unknown}");

        writer.shutdown().await.unwrap();
        server.await.unwrap();
    });
    assert_eq!(titles(&root.db()), ["Milk", "Reunión"]);
}

#[test]
fn leaving_waits_for_the_call_in_progress_and_starts_no_other() {
    let turns = tools::Turns::default();
    let (started, running) = std::sync::mpsc::channel();
    let finished = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let call = {
        let (turns, finished) = (turns.clone(), finished.clone());
        std::thread::spawn(move || {
            turns.take(|| {
                started.send(()).unwrap();
                std::thread::sleep(Duration::from_millis(150));
                finished.store(true, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })
        })
    };
    running.recv().unwrap();
    turns.close();
    assert!(finished.load(std::sync::atomic::Ordering::SeqCst));
    call.join().unwrap().unwrap();
    let refused = turns.take(|| Ok(())).unwrap_err();
    assert_eq!(refused.code, ErrorCode::AppBusy);
}

#[test]
fn a_server_leaves_even_before_the_assistant_speaks() {
    let root = Root::new("leave");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let (_client, server) = tokio::io::duplex(1024);
        let (ask, leave) = futures::channel::oneshot::channel();
        ask.send(()).unwrap();
        let served = crate::serve_until(
            ObrivaServer::new(root.0.clone()),
            tokio::io::split(server),
            leave,
        );
        let left = tokio::time::timeout(Duration::from_secs(10), served).await;
        assert!(left.unwrap().unwrap());
    });
}

#[test]
fn the_client_config_starts_this_executable() {
    let path = r#"C:\Users\Ana María\Apps "x"\obriva.exe"#;
    let config = crate::client_config(Path::new(path)).unwrap();
    let config: Value = serde_json::from_str(&config).unwrap();
    assert_eq!(
        config,
        json!({ "mcpServers": { "obriva": { "command": path, "args": ["--mcp"] } } })
    );
}
