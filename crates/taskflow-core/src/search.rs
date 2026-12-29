//! Search across the whole workspace, used by the command palette.

use crate::cita::CitaId;
use crate::entorno::EntornoId;
use crate::proyecto::ProyectoId;
use crate::tarea::TareaId;
use crate::workspace::Workspace;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SearchTarget {
    Entorno(EntornoId),
    Proyecto(ProyectoId),
    Tarea(TareaId),
    Cita(CitaId),
}

/// One match, with what a result row needs to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit<'a> {
    pub target: SearchTarget,
    pub title: &'a str,
    /// Project of a task, or space of a project or appointment.
    pub context: &'a str,
    /// Due date of a task or start date of an appointment.
    pub date: Option<&'a str>,
    pub completed: bool,
    pub archived: bool,
}

/// Lowercase text without accents, so "reunion" finds "Reunión".
pub fn fold_text(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

/// How well `query` matches: lower is better, `None` when a word is missing.
/// Every word must appear in the title or in the extra text.
pub fn match_rank(query: &str, title: &str, extra: &[&str]) -> Option<u8> {
    let query = fold_text(query.trim());
    let title = fold_text(title);
    let extra: Vec<String> = extra.iter().map(|text| fold_text(text)).collect();
    let mut only_title = true;
    for word in query.split_whitespace() {
        if title.contains(word) {
            continue;
        }
        only_title = false;
        if !extra.iter().any(|text| text.contains(word)) {
            return None;
        }
    }
    let first_word = query.split_whitespace().next().unwrap_or_default();
    let starts_a_word = title
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word.starts_with(first_word));
    Some(if title.starts_with(&query) {
        0
    } else if only_title && starts_a_word {
        1
    } else if only_title {
        2
    } else {
        3
    })
}

impl Workspace {
    /// Best matches for `query` in spaces, projects, tasks and appointments.
    /// Open work goes before completed work, and archived work goes last.
    pub fn search(&self, query: &str, limit: usize) -> Vec<SearchHit<'_>> {
        if query.trim().is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<(u8, SearchHit<'_>)> = Vec::new();

        for entorno in self.entornos() {
            if let Some(rank) = match_rank(query, entorno.name(), &[]) {
                hits.push((
                    rank,
                    SearchHit {
                        target: SearchTarget::Entorno(entorno.id()),
                        title: entorno.name(),
                        context: "",
                        date: None,
                        completed: false,
                        archived: false,
                    },
                ));
            }
        }

        for proyecto in self.proyectos() {
            let context = self
                .entorno(proyecto.entorno_id())
                .map_or("", |entorno| entorno.name());
            if let Some(rank) = match_rank(query, proyecto.name(), &[context]) {
                hits.push((
                    rank,
                    SearchHit {
                        target: SearchTarget::Proyecto(proyecto.id()),
                        title: proyecto.name(),
                        context,
                        date: None,
                        completed: false,
                        archived: proyecto.is_archived(),
                    },
                ));
            }
        }

        for tarea in self.tareas() {
            let Some(proyecto) = self.proyecto(tarea.proyecto_id()) else {
                continue;
            };
            let mut extra = vec![tarea.notes(), proyecto.name()];
            extra.extend(tarea.tags().iter().map(String::as_str));
            extra.extend(tarea.subtareas().iter().map(|sub| sub.title()));
            if let Some(rank) = match_rank(query, tarea.title(), &extra) {
                hits.push((
                    rank,
                    SearchHit {
                        target: SearchTarget::Tarea(tarea.id()),
                        title: tarea.title(),
                        context: proyecto.name(),
                        date: tarea.due_date(),
                        completed: self.is_tarea_completed(tarea),
                        archived: tarea.is_archived() || proyecto.is_archived(),
                    },
                ));
            }
        }

        for cita in self.citas() {
            let context = self
                .entorno(cita.entorno_id())
                .map_or("", |entorno| entorno.name());
            let extra = [cita.location(), cita.notes(), context];
            if let Some(rank) = match_rank(query, cita.title(), &extra) {
                hits.push((
                    rank,
                    SearchHit {
                        target: SearchTarget::Cita(cita.id()),
                        title: cita.title(),
                        context,
                        date: Some(cita.date()),
                        completed: false,
                        archived: false,
                    },
                ));
            }
        }

        hits.sort_by_key(|(rank, hit)| (hit.archived, hit.completed, *rank));
        hits.into_iter().take(limit).map(|(_, hit)| hit).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tarea::{Priority, Recurrence, TareaDetails};

    fn titles(hits: Vec<SearchHit<'_>>) -> Vec<&str> {
        hits.into_iter().map(|hit| hit.title).collect()
    }

    #[test]
    fn finds_work_anywhere_ignoring_accents_and_word_order() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Trabajo").unwrap();
        let p = ws.create_proyecto(e, "Obriva").unwrap();
        let t = ws.create_tarea(p, "Preparar la reunión").unwrap();
        ws.create_tarea(p, "Comprar café").unwrap();
        ws.update_tarea(
            t,
            TareaDetails {
                title: "Preparar la reunión".into(),
                priority: Priority::None,
                due_date: None,
                notes: "Con el equipo de diseño".into(),
                tags: vec!["cliente".into()],
                recurrence: Recurrence::None,
            },
        )
        .unwrap();
        ws.create_subtarea(t, "Imprimir agenda").unwrap();

        for query in ["reunion", "REUNIÓN prep", "diseno", "cliente", "imprimir", "obriva reunion"] {
            assert_eq!(titles(ws.search(query, 10)), vec!["Preparar la reunión"], "{query}");
        }
        assert!(ws.search("reunion marte", 10).is_empty());
        assert!(ws.search("   ", 10).is_empty());
        assert_eq!(ws.search("obriva", 10)[0].target, SearchTarget::Proyecto(p));
        assert_eq!(ws.search("obriva", 1).len(), 1);
    }

    #[test]
    fn open_work_goes_first_and_archived_work_last() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Casa").unwrap();
        let p = ws.create_proyecto(e, "Tareas").unwrap();
        let archived = ws.create_tarea(p, "Pintar").unwrap();
        let done = ws.create_tarea(p, "Pintar puerta").unwrap();
        ws.create_tarea(p, "Volver a pintar").unwrap();
        ws.toggle_tarea(archived).unwrap();
        ws.toggle_tarea(done).unwrap();
        ws.set_tarea_archived(archived, true).unwrap();

        let hits = ws.search("pintar", 10);
        assert!(hits[2].archived);
        assert_eq!(titles(hits), vec!["Volver a pintar", "Pintar puerta", "Pintar"]);
    }
}
