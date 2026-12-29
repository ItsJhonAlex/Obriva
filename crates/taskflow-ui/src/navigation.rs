//! Moving the keyboard highlight through what a view shows. A list is a single
//! column; a Kanban board has one per column.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// Column and row of `item`.
pub fn position_of<T: PartialEq>(columns: &[Vec<T>], item: &T) -> Option<(usize, usize)> {
    columns.iter().enumerate().find_map(|(column, items)| {
        let row = items.iter().position(|other| other == item)?;
        Some((column, row))
    })
}

/// Item reached from `current`. It stops at the ends and skips empty columns.
/// Without a current item it starts at the first one, or at the last one of
/// the first column when going up.
pub fn next_item<T: Copy + PartialEq>(
    columns: &[Vec<T>],
    current: Option<T>,
    direction: Direction,
) -> Option<T> {
    let Some((column, row)) = current.and_then(|item| position_of(columns, &item)) else {
        let first = columns.iter().find(|items| !items.is_empty())?;
        return match direction {
            Direction::Up => first.last().copied(),
            _ => first.first().copied(),
        };
    };
    let items = &columns[column];
    match direction {
        Direction::Up => items.get(row.saturating_sub(1)).copied(),
        Direction::Down => items.get((row + 1).min(items.len() - 1)).copied(),
        Direction::Left => beside(columns[..column].iter().rev(), row),
        Direction::Right => beside(columns[column + 1..].iter(), row),
    }
    .or(current)
}

fn beside<'a, T: Copy + 'a>(
    mut columns: impl Iterator<Item = &'a Vec<T>>,
    row: usize,
) -> Option<T> {
    let items = columns.find(|items| !items.is_empty())?;
    items.get(row.min(items.len() - 1)).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::{Down, Left, Right, Up};

    #[test]
    fn a_list_moves_one_by_one_and_stops_at_the_ends() {
        let list = [vec![1, 2, 3]];
        assert_eq!(next_item(&list, None, Down), Some(1));
        assert_eq!(next_item(&list, None, Up), Some(3));
        assert_eq!(next_item(&list, Some(1), Down), Some(2));
        assert_eq!(next_item(&list, Some(3), Down), Some(3));
        assert_eq!(next_item(&list, Some(1), Up), Some(1));
        assert_eq!(next_item(&list, Some(2), Left), Some(2));
        // The highlighted task was filtered out: start again.
        assert_eq!(next_item(&list, Some(9), Down), Some(1));
        assert_eq!(next_item::<i32>(&[vec![]], None, Down), None);
        assert_eq!(next_item::<i32>(&[], Some(1), Down), None);
    }

    #[test]
    fn a_board_moves_across_columns_and_skips_empty_ones() {
        let board = [vec![1, 2, 3], vec![], vec![4], vec![]];
        assert_eq!(next_item(&board, Some(3), Right), Some(4));
        assert_eq!(next_item(&board, Some(4), Right), Some(4));
        assert_eq!(next_item(&board, Some(4), Left), Some(1));
        assert_eq!(next_item(&board, Some(1), Left), Some(1));
        assert_eq!(position_of(&board, &4), Some((2, 0)));
        assert_eq!(position_of(&board, &9), None);
    }
}
