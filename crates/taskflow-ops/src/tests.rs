//! Every test goes through the JSON an assistant sends.

use serde_json::{Value, json};
use taskflow_core::Workspace;

use crate::{ErrorCode, OpError, Operation, Outcome, Target, execute};

/// A Tuesday.
const TODAY: &str = "2026-12-29";

fn op(tool: &str, arguments: Value) -> Operation {
    serde_json::from_value(json!({ "tool": tool, "arguments": arguments }))
        .unwrap_or_else(|error| panic!("{tool}: {error}"))
}

fn run(ws: &mut Workspace, tool: &str, arguments: Value) -> Value {
    match execute(ws, &op(tool, arguments), TODAY) {
        Ok(Outcome::Answer(value)) => value,
        Ok(Outcome::Changed { workspace, result }) => {
            *ws = *workspace;
            result
        }
        Err(error) => panic!("{tool}: {error}"),
    }
}

fn fail(ws: &Workspace, tool: &str, arguments: Value) -> OpError {
    match execute(ws, &op(tool, arguments), TODAY) {
        Err(error) => error,
        Ok(outcome) => panic!("{tool} should fail, but gave {outcome:?}"),
    }
}

fn is_answer(ws: &Workspace, tool: &str, arguments: Value) -> bool {
    matches!(
        execute(ws, &op(tool, arguments), TODAY),
        Ok(Outcome::Answer(_))
    )
}

/// Space 1 with the checklist project 1 and the Kanban project 2, whose
/// columns are 4 (To do), 5 (Doing) and 6 (Done).
fn fixture() -> Workspace {
    let mut ws = Workspace::new();
    run(&mut ws, "create_space", json!({ "name": "Work" }));
    run(
        &mut ws,
        "create_project",
        json!({ "space_id": 1, "name": "Home" }),
    );
    run(
        &mut ws,
        "create_project",
        json!({ "space_id": 1, "name": "Site", "board": "kanban" }),
    );
    ws
}

fn titles(list: &Value) -> Vec<&str> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|item| item["title"].as_str().unwrap())
        .collect()
}

#[test]
fn operations_survive_the_trip_between_server_and_app() {
    let edit = op(
        "update_task",
        json!({ "task_id": 3, "due_date": null, "title": "New" }),
    );
    let sent = serde_json::to_value(&edit).unwrap();
    assert_eq!(
        sent["arguments"],
        json!({ "task_id": 3, "due_date": null, "title": "New" })
    );
    assert_eq!(serde_json::from_value::<Operation>(sent).unwrap(), edit);

    let overview: Operation = serde_json::from_value(json!({ "tool": "get_overview" })).unwrap();
    assert_eq!(overview, Operation::GetOverview);

    // A misspelled field must not be ignored.
    let typo = json!({ "tool": "update_task", "arguments": { "task_id": 3, "due": "x" } });
    assert!(serde_json::from_value::<Operation>(typo).is_err());
}

#[test]
fn schemas_are_self_contained_and_only_require_what_is_needed() {
    let schema = schemars::schema_for!(crate::UpdateAppointment).to_value();
    assert_eq!(schema["required"], json!(["appointment_id"]));
    assert_eq!(schema["additionalProperties"], json!(false));
    let text = schema.to_string();
    assert!(!text.contains("$ref"), "{text}");
    assert_eq!(
        schema["properties"]["location"]["type"],
        json!(["string", "null"])
    );
    assert!(
        schema["properties"]["occurrence"]["description"]
            .as_str()
            .unwrap()
            .contains("only the one on this date")
    );
}

#[test]
fn overview_lists_spaces_projects_columns_and_totals() {
    let mut ws = fixture();
    run(
        &mut ws,
        "create_task",
        json!({ "project_id": 2, "title": "Card" }),
    );
    let overview = run(&mut ws, "get_overview", json!(null));
    assert_eq!(overview["today"], TODAY);
    assert_eq!(overview["weekday"], "Tuesday");
    assert_eq!(overview["totals"]["open_tasks"], 1);
    let site = &overview["spaces"][0]["projects"][1];
    assert_eq!(site["board"], "kanban");
    assert_eq!(site["open_tasks"], 1);
    assert_eq!(site["columns"][0]["id"], 4);
    assert_eq!(site["columns"][0]["tasks"], 1);
    assert_eq!(site["columns"][2]["done"], true);
}

#[test]
fn spaces_and_projects_are_created_and_edited_in_part() {
    let mut ws = fixture();
    run(
        &mut ws,
        "update_space",
        json!({ "space_id": 1, "color": "teal", "icon": "★" }),
    );
    let renamed = run(
        &mut ws,
        "update_space",
        json!({ "space_id": 1, "name": "Job" }),
    );
    assert_eq!(
        renamed["space"],
        json!({ "id": 1, "name": "Job", "color": "teal", "icon": "★" })
    );
    let cleared = run(
        &mut ws,
        "update_space",
        json!({ "space_id": 1, "icon": null }),
    );
    assert_eq!(cleared["space"]["icon"], json!(null));

    let archived = run(
        &mut ws,
        "update_project",
        json!({ "project_id": 1, "archived": true, "board": "kanban" }),
    );
    assert_eq!(archived["project"]["archived"], true);
    assert_eq!(archived["project"]["name"], "Home");

    let duplicate = fail(
        &ws,
        "create_project",
        json!({ "space_id": 1, "name": "home" }),
    );
    assert_eq!(duplicate.code, ErrorCode::Invalid);
    let missing = fail(&ws, "create_project", json!({ "space_id": 9, "name": "X" }));
    assert_eq!(missing.code, ErrorCode::NotFound);
    assert!(missing.message.contains("get_overview"));
}

#[test]
fn a_failed_edit_leaves_nothing_half_done() {
    let mut ws = fixture();
    run(
        &mut ws,
        "create_task",
        json!({ "project_id": 1, "title": "Task" }),
    );
    let before = ws.clone();
    for arguments in [
        json!({ "task_id": 1, "title": "Other", "due_date": "2026-02-30" }),
        json!({ "task_id": 1, "title": "Other", "recurrence": "yearly" }),
        json!({ "task_id": 1, "title": "Other", "recurrence": "every:100:days" }),
        // Edits the title and then finds that the task is still open.
        json!({ "task_id": 1, "title": "Other", "archived": true }),
    ] {
        assert_eq!(fail(&ws, "update_task", arguments).code, ErrorCode::Invalid);
    }
    fail(
        &ws,
        "create_task",
        json!({ "project_id": 1, "title": "New", "subtasks": ["ok", " "] }),
    );
    assert_eq!(ws, before);
}

#[test]
fn columns_are_placed_edited_and_deleted_keeping_their_cards() {
    let mut ws = fixture();
    let created = run(
        &mut ws,
        "create_column",
        json!({ "project_id": 2, "name": "Review", "limit": 3, "position": 1 }),
    );
    assert_eq!(created["column"]["id"], 7);
    assert_eq!(created["column"]["position"], 1);
    assert_eq!(created["column"]["limit"], 3);

    let edited = run(
        &mut ws,
        "update_column",
        json!({ "column_id": 7, "limit": null, "position": 99 }),
    );
    assert_eq!(edited["column"]["position"], 3);
    assert_eq!(edited["column"]["limit"], json!(null));
    assert_eq!(edited["column"]["name"], "Review");

    run(
        &mut ws,
        "create_task",
        json!({ "project_id": 2, "title": "Card", "column_id": 7 }),
    );
    run(
        &mut ws,
        "update_column",
        json!({ "column_id": 7, "done": true }),
    );
    let card = run(&mut ws, "get_task", json!({ "task_id": 1 }));
    assert_eq!(card["task"]["completed"], true);
    assert_eq!(card["task"]["completed_on"], TODAY);

    let deleted = run(&mut ws, "delete_column", json!({ "column_id": 7 }));
    assert_eq!(deleted["moved_tasks"], 1);
    assert_eq!(deleted["moved_to"], json!({ "id": 6, "name": "Done" }));

    run(&mut ws, "delete_column", json!({ "column_id": 6 }));
    run(&mut ws, "delete_column", json!({ "column_id": 5 }));
    let last = fail(&ws, "delete_column", json!({ "column_id": 4 }));
    assert_eq!(last.code, ErrorCode::Invalid);
}

#[test]
fn a_new_task_goes_to_the_board_of_its_project() {
    let mut ws = fixture();
    let listed = run(
        &mut ws,
        "create_task",
        json!({
            "project_id": 1,
            "title": " Pay rent ",
            "notes": "By transfer",
            "priority": "high",
            "due_date": "2026-12-31",
            "tags": ["#money", "Money"],
            "recurrence": "every:1:months",
            "subtasks": ["Check balance", "Send"],
        }),
    );
    let task = &listed["task"];
    assert_eq!(task["title"], "Pay rent");
    assert_eq!(task["board"], "checklist");
    assert_eq!(task["priority"], "high");
    assert_eq!(task["tags"], json!(["money"]));
    assert_eq!(task["recurrence"], "monthly");
    assert_eq!(titles(&task["subtasks"]), ["Check balance", "Send"]);

    let card = run(
        &mut ws,
        "create_task",
        json!({ "project_id": 2, "title": "Card" }),
    );
    assert_eq!(card["task"]["column_id"], 4);

    // Columns of a checklist project, and of another project.
    fail(
        &ws,
        "create_task",
        json!({ "project_id": 1, "title": "X", "column_id": 1 }),
    );
    let foreign = fail(
        &ws,
        "create_task",
        json!({ "project_id": 2, "title": "X", "column_id": 1 }),
    );
    assert!(foreign.message.contains("belongs to project 1"));
}

#[test]
fn null_clears_a_task_field_and_an_absent_one_stays() {
    let mut ws = fixture();
    run(
        &mut ws,
        "create_task",
        json!({
            "project_id": 1, "title": "Task", "notes": "Some", "due_date": "2027-01-05",
            "tags": ["a"], "recurrence": "weekly",
        }),
    );
    let edited = run(
        &mut ws,
        "update_task",
        json!({ "task_id": 1, "notes": null, "recurrence": null }),
    );
    assert_eq!(edited["task"]["notes"], "");
    assert_eq!(edited["task"]["recurrence"], "none");
    assert_eq!(edited["task"]["due_date"], "2027-01-05");
    assert_eq!(edited["task"]["tags"], json!(["a"]));

    let same = json!({ "task_id": 1, "title": "Task" });
    assert!(
        is_answer(&ws, "update_task", same),
        "an edit that changes nothing must not be saved"
    );
}

#[test]
fn completing_is_explicit_and_creates_the_next_repetition() {
    let mut ws = fixture();
    run(
        &mut ws,
        "create_task",
        json!({
            "project_id": 1, "title": "Report", "due_date": "2026-12-29", "recurrence": "weekly",
        }),
    );
    let done = run(&mut ws, "complete_task", json!({ "task_id": 1 }));
    assert_eq!(done["task"]["completed"], true);
    assert_eq!(done["next_task"]["due_date"], "2027-01-05");
    assert_eq!(ws.tareas().len(), 2);

    assert!(is_answer(&ws, "complete_task", json!({ "task_id": 1 })));

    run(
        &mut ws,
        "update_task",
        json!({ "task_id": 1, "archived": true }),
    );
    let reopen = json!({ "task_id": 1, "completed": false });
    assert!(
        fail(&ws, "complete_task", reopen.clone())
            .message
            .contains("archived")
    );
    run(
        &mut ws,
        "update_task",
        json!({ "task_id": 1, "archived": false }),
    );
    let reopened = run(&mut ws, "complete_task", reopen);
    assert_eq!(reopened["task"]["completed"], false);

    // Without a column for completed cards there is nowhere to move it.
    run(
        &mut ws,
        "create_task",
        json!({ "project_id": 2, "title": "Card" }),
    );
    run(
        &mut ws,
        "update_column",
        json!({ "column_id": 6, "done": false }),
    );
    let stuck = fail(&ws, "complete_task", json!({ "task_id": 3 }));
    assert!(stuck.message.contains("update_column"));
}

#[test]
fn tasks_move_within_a_list_to_a_column_and_to_another_project() {
    let mut ws = fixture();
    for title in ["A", "B", "C"] {
        run(
            &mut ws,
            "create_task",
            json!({ "project_id": 1, "title": title }),
        );
    }
    let order = |ws: &mut Workspace, project: u64| {
        let list = run(ws, "list_tasks", json!({ "project_id": project }));
        titles(&list["tasks"]).join("")
    };
    run(&mut ws, "move_task", json!({ "task_id": 3, "position": 0 }));
    assert_eq!(order(&mut ws, 1), "CAB");
    run(
        &mut ws,
        "move_task",
        json!({ "task_id": 3, "position": 50 }),
    );
    assert_eq!(order(&mut ws, 1), "ABC");

    let moved = run(
        &mut ws,
        "move_task",
        json!({ "task_id": 1, "project_id": 2, "column_id": 5 }),
    );
    assert_eq!(moved["task"]["column"], "Doing");
    run(
        &mut ws,
        "move_task",
        json!({ "task_id": 2, "project_id": 2, "column_id": 5, "position": 0 }),
    );
    let doing = run(&mut ws, "list_tasks", json!({ "column_id": 5 }));
    assert_eq!(titles(&doing["tasks"]), ["B", "A"]);

    let finished = run(
        &mut ws,
        "move_task",
        json!({ "task_id": 1, "column_id": 6 }),
    );
    assert_eq!(finished["task"]["completed"], true);

    fail(&ws, "move_task", json!({ "task_id": 1 }));
    // The column is of project 2, and task 3 stays in project 1.
    fail(&ws, "move_task", json!({ "task_id": 3, "column_id": 5 }));
    fail(&ws, "move_task", json!({ "task_id": 3, "column_id": 1 }));

    run(
        &mut ws,
        "update_task",
        json!({ "task_id": 1, "archived": true }),
    );
    assert!(
        fail(&ws, "move_task", json!({ "task_id": 1, "column_id": 5 }))
            .message
            .contains("archived")
    );
}

#[test]
fn subtasks_are_added_edited_and_deleted() {
    let mut ws = fixture();
    run(
        &mut ws,
        "create_task",
        json!({ "project_id": 1, "title": "Trip", "subtasks": ["Tickets"] }),
    );
    run(
        &mut ws,
        "add_subtask",
        json!({ "task_id": 1, "title": "Hotel" }),
    );
    let edited = run(
        &mut ws,
        "update_subtask",
        json!({ "task_id": 1, "subtask_id": 2, "done": true }),
    );
    assert_eq!(
        edited["task"]["subtasks"][1],
        json!({ "id": 2, "title": "Hotel", "done": true })
    );
    let again = json!({ "task_id": 1, "subtask_id": 2, "done": true });
    assert!(is_answer(&ws, "update_subtask", again));

    run(
        &mut ws,
        "delete_subtask",
        json!({ "task_id": 1, "subtask_id": 1 }),
    );
    let gone = fail(
        &ws,
        "delete_subtask",
        json!({ "task_id": 1, "subtask_id": 1 }),
    );
    assert_eq!(gone.code, ErrorCode::NotFound);

    run(&mut ws, "delete_task", json!({ "task_id": 1 }));
    assert!(ws.tareas().is_empty());
}

#[test]
fn list_tasks_filters_sorts_and_reports_the_total() {
    let mut ws = fixture();
    for (project, title, due, tag) in [
        (1, "Later", Some("2027-01-10"), "home"),
        (1, "Late", Some("2026-12-01"), "home"),
        (2, "Undated", None, "web"),
        (2, "Now", Some(TODAY), "web"),
    ] {
        run(
            &mut ws,
            "create_task",
            json!({ "project_id": project, "title": title, "due_date": due, "tags": [tag] }),
        );
    }
    let found = |ws: &mut Workspace, arguments: Value| -> Vec<String> {
        let list = run(ws, "list_tasks", arguments);
        titles(&list["tasks"])
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(
        found(&mut ws, json!({})),
        ["Late", "Now", "Later", "Undated"]
    );
    assert_eq!(found(&mut ws, json!({ "due": "overdue" })), ["Late"]);
    assert_eq!(found(&mut ws, json!({ "due": "upcoming" })), ["Later"]);
    assert_eq!(found(&mut ws, json!({ "due": "unscheduled" })), ["Undated"]);
    assert_eq!(found(&mut ws, json!({ "tag": "#WEB" })), ["Now", "Undated"]);

    let page = run(&mut ws, "list_tasks", json!({ "limit": 1 }));
    assert_eq!((&page["total"], &page["returned"]), (&json!(4), &json!(1)));

    // Archived tasks and archived projects only appear when asked for.
    run(&mut ws, "complete_task", json!({ "task_id": 2 }));
    run(
        &mut ws,
        "update_task",
        json!({ "task_id": 2, "archived": true }),
    );
    run(
        &mut ws,
        "update_project",
        json!({ "project_id": 2, "archived": true }),
    );
    assert_eq!(found(&mut ws, json!({ "status": "all" })), ["Later"]);
    assert_eq!(
        found(&mut ws, json!({ "archived": true })),
        ["Now", "Undated", "Late"]
    );
    assert_eq!(
        found(&mut ws, json!({ "project_id": 2 })),
        ["Undated", "Now"]
    );
    assert_eq!(
        fail(&ws, "list_tasks", json!({ "project_id": 9 })).code,
        ErrorCode::NotFound
    );
}

#[test]
fn search_finds_every_kind_of_item() {
    let mut ws = fixture();
    run(
        &mut ws,
        "create_task",
        json!({ "project_id": 1, "title": "Preparar reunión" }),
    );
    run(
        &mut ws,
        "create_appointment",
        json!({
            "space_id": 1, "title": "Reunión", "date": TODAY,
            "start_time": "09:00", "end_time": "10:00",
        }),
    );
    let found = run(&mut ws, "search", json!({ "query": "reunion" }));
    assert_eq!(found["total"], 2);
    assert_eq!(found["results"][0]["type"], "appointment");
    assert_eq!(found["results"][1]["type"], "task");
    fail(&ws, "search", json!({ "query": "  " }));
}

/// Appointment 1: every week from Monday 2026-12-28, in project 2.
fn with_series() -> Workspace {
    let mut ws = fixture();
    run(
        &mut ws,
        "create_appointment",
        json!({
            "project_id": 2, "title": "Standup", "date": "2026-12-28", "start_time": "09:00",
            "end_time": "09:15", "recurrence": "weekly", "reminder_minutes": 10,
        }),
    );
    ws
}

fn dates(ws: &mut Workspace, from: &str, to: &str) -> Vec<String> {
    let list = run(ws, "list_appointments", json!({ "from": from, "to": to }));
    list["appointments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| format!("{} {}", item["date"].as_str().unwrap(), item["id"]))
        .collect()
}

#[test]
fn a_series_needs_to_know_which_dates_to_change() {
    let mut ws = with_series();
    let edit = json!({ "appointment_id": 1, "start_time": "08:00" });
    assert!(
        fail(&ws, "update_appointment", edit)
            .message
            .contains("occurrence")
    );
    assert!(
        fail(&ws, "delete_appointment", json!({ "appointment_id": 1 }))
            .message
            .contains("series")
    );
    let both = json!({ "appointment_id": 1, "occurrence": "2027-01-04", "series": true });
    fail(&ws, "delete_appointment", both);
    let other_day = json!({ "appointment_id": 1, "occurrence": "2027-01-05" });
    fail(&ws, "delete_appointment", other_day);

    let one = run(
        &mut ws,
        "update_appointment",
        json!({ "appointment_id": 1, "occurrence": "2027-01-04", "date": "2027-01-05" }),
    );
    assert_eq!(one["appointment"]["id"], 2);
    assert_eq!(one["appointment"]["recurrence"], "none");
    assert_eq!(one["appointment"]["reminder_minutes"], 10);
    assert_eq!(one["separated_from"], 1);
    run(
        &mut ws,
        "delete_appointment",
        json!({ "appointment_id": 1, "occurrence": "2027-01-11" }),
    );
    assert_eq!(
        dates(&mut ws, "2026-12-28", "2027-01-18"),
        ["2026-12-28 1", "2027-01-05 2", "2027-01-18 1"]
    );

    // The whole series moves one day, and so do the dates it skips.
    run(
        &mut ws,
        "update_appointment",
        json!({ "appointment_id": 1, "series": true, "date": "2026-12-29" }),
    );
    assert_eq!(
        dates(&mut ws, "2026-12-28", "2027-01-19"),
        ["2026-12-29 1", "2027-01-05 2", "2027-01-19 1"]
    );
    run(
        &mut ws,
        "delete_appointment",
        json!({ "appointment_id": 1, "series": true }),
    );
    assert_eq!(ws.citas().len(), 1);
}

#[test]
fn appointments_are_validated_and_edited_in_part() {
    let mut ws = with_series();
    run(&mut ws, "create_space", json!({ "name": "Personal" }));
    let base = json!({
        "space_id": 1, "title": "Dentist", "date": "2027-01-02",
        "start_time": "10:00", "end_time": "11:00",
    });
    let with = |field: &str, value: Value| {
        let mut arguments = base.clone();
        arguments[field] = value;
        arguments
    };
    for bad in [
        with("date", json!("2027-02-30")),
        with("end_time", json!("10:00")),
        with("until", json!("2027-03-01")),
        with("reminder_minutes", json!(20_000)),
        with("recurrence", json!("sometimes")),
        // Project 2 is of space 1.
        json!({
            "space_id": 2, "project_id": 2, "title": "X", "date": "2027-01-02",
            "start_time": "10:00", "end_time": "11:00",
        }),
        json!({ "title": "X", "date": "2027-01-02", "start_time": "10:00", "end_time": "11:00" }),
    ] {
        assert_eq!(
            fail(&ws, "create_appointment", bad).code,
            ErrorCode::Invalid
        );
    }

    run(
        &mut ws,
        "create_appointment",
        with("location", json!("Clinic")),
    );
    // Not recurring, so it needs neither occurrence nor series.
    let edited = run(
        &mut ws,
        "update_appointment",
        json!({ "appointment_id": 2, "project_id": 2, "reminder_minutes": 0 }),
    );
    assert_eq!(edited["appointment"]["project"], "Site");
    assert_eq!(edited["appointment"]["location"], "Clinic");
    assert_eq!(edited["appointment"]["reminder_minutes"], 0);

    // It cannot change space while it is linked to a project of the first one.
    fail(
        &ws,
        "update_appointment",
        json!({ "appointment_id": 2, "space_id": 2 }),
    );
    let moved = run(
        &mut ws,
        "update_appointment",
        json!({
            "appointment_id": 2, "space_id": 2, "project_id": null, "location": null,
            "reminder_minutes": null,
        }),
    );
    assert_eq!(moved["appointment"]["space"], "Personal");
    assert_eq!(moved["appointment"]["location"], "");
    assert_eq!(moved["appointment"]["reminder_minutes"], json!(null));

    fail(
        &ws,
        "update_appointment",
        json!({ "appointment_id": 1, "occurrence": "2027-01-04", "recurrence": "daily" }),
    );
    for range in [
        json!({ "from": "2027-01-02", "to": "2027-01-01" }),
        json!({ "from": "2027-01-01", "to": "2029-01-01" }),
        json!({ "from": "soon" }),
    ] {
        fail(&ws, "list_appointments", range);
    }
}

#[test]
fn deleting_a_project_needs_the_code_of_its_current_content() {
    let mut ws = with_series();
    run(
        &mut ws,
        "create_task",
        json!({ "project_id": 2, "title": "Card" }),
    );
    let arguments = json!({ "project_id": 2 });
    assert!(is_answer(&ws, "delete_project", arguments.clone()));
    let preview = run(&mut ws, "delete_project", arguments);
    assert_eq!(preview["confirmation_required"], true);
    let lost = &preview["would_delete"];
    assert_eq!(lost["name"], "Site");
    assert_eq!(
        lost["tasks"],
        json!({ "count": 1, "open": 1, "titles": ["Card"] })
    );
    assert_eq!(lost["appointments_kept_without_project"]["count"], 1);

    let code = preview["confirmation"].clone();
    run(
        &mut ws,
        "update_task",
        json!({ "task_id": 1, "notes": "Important" }),
    );
    let confirmed = json!({ "project_id": 2, "confirmation": code });
    let stale = fail(&ws, "delete_project", confirmed);
    assert_eq!(stale.code, ErrorCode::ConfirmationRejected);

    let code = run(&mut ws, "delete_project", json!({ "project_id": 2 }))["confirmation"].clone();
    // The code of one project says nothing about another.
    let other = json!({ "project_id": 1, "confirmation": code });
    assert_eq!(
        fail(&ws, "delete_project", other).code,
        ErrorCode::ConfirmationRejected
    );
    run(
        &mut ws,
        "delete_project",
        json!({ "project_id": 2, "confirmation": code }),
    );
    assert_eq!(ws.proyectos().len(), 1);
    assert!(ws.tareas().is_empty());
    assert_eq!(ws.citas()[0].proyecto_id(), None);
}

#[test]
fn deleting_a_space_says_everything_inside_it() {
    let mut ws = with_series();
    for number in 0..60 {
        run(
            &mut ws,
            "create_task",
            json!({ "project_id": 1, "title": format!("Task {number}") }),
        );
    }
    run(&mut ws, "complete_task", json!({ "task_id": 1 }));
    let preview = run(&mut ws, "delete_space", json!({ "space_id": 1 }));
    let lost = &preview["would_delete"];
    assert_eq!(
        lost["projects"],
        json!({ "count": 2, "titles": ["Home", "Site"] })
    );
    assert_eq!(lost["tasks"]["count"], 60);
    assert_eq!(lost["tasks"]["open"], 59);
    assert_eq!(lost["tasks"]["titles"].as_array().unwrap().len(), 50);
    assert_eq!(lost["tasks"]["titles"][0], "Task 1");
    assert_eq!(lost["appointments"]["titles"], json!(["Standup"]));

    run(
        &mut ws,
        "delete_space",
        json!({ "space_id": 1, "confirmation": preview["confirmation"] }),
    );
    assert!(ws.entornos().is_empty() && ws.tareas().is_empty() && ws.citas().is_empty());
}

#[test]
fn targets_cover_what_changes_and_what_is_inside_a_deletion() {
    let mut ws = with_series();
    run(
        &mut ws,
        "create_task",
        json!({ "project_id": 2, "title": "Card" }),
    );
    let task = Target::Task(ws.tareas()[0].id());
    let appointment = Target::Appointment(ws.citas()[0].id());
    let targets = |tool: &str, arguments: Value| op(tool, arguments).targets(&ws);

    assert_eq!(
        targets("update_task", json!({ "task_id": 1, "title": "X" })),
        [task]
    );
    let space = targets("delete_space", json!({ "space_id": 1 }));
    assert!(space.contains(&task) && space.contains(&appointment));
    let project = targets("delete_project", json!({ "project_id": 2 }));
    assert!(project.contains(&task) && project.contains(&appointment));
    assert!(!targets("delete_project", json!({ "project_id": 1 })).contains(&task));

    // Renaming a column leaves its cards alone; making it "done" does not.
    let rename = json!({ "column_id": 4, "name": "Next" });
    assert!(!targets("update_column", rename).contains(&task));
    let finish = json!({ "column_id": 4, "done": true });
    assert!(targets("update_column", finish).contains(&task));
    assert!(targets("delete_column", json!({ "column_id": 4 })).contains(&task));

    let create = json!({ "project_id": 2, "title": "New" });
    assert!(targets("create_task", create).is_empty());
    assert!(targets("get_task", json!({ "task_id": 1 })).is_empty());
}

#[test]
fn only_queries_read_and_only_deletions_delete() {
    let read = op("get_task", json!({ "task_id": 1 }));
    let write = op("complete_task", json!({ "task_id": 1 }));
    let delete = op("delete_task", json!({ "task_id": 1 }));
    assert_eq!((read.reads(), read.deletes()), (true, false));
    assert_eq!((write.reads(), write.deletes()), (false, false));
    assert_eq!((delete.reads(), delete.deletes()), (false, true));
}
