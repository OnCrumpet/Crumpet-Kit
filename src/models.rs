//! Changing what a list on screen shows without making the list again.
//!
//! The pages are made again whenever something they show may have changed, which is
//! often: every background job that ends asks for it. Handing the interface a new
//! list each time made it take every row and tile down and build them again, in the
//! middle of whatever the person was doing with the remote, though almost always
//! nothing they could see had changed. Here the list that is there is kept, and only
//! the rows that differ are written.

use slint::{Model, ModelRc, VecModel};

/// Make `current` hold `new`. The list is kept and changed in place where it is one
/// of ours: nothing is returned then. Otherwise the list to set in its place is.
pub fn put<T: Clone + PartialEq + 'static>(current: ModelRc<T>, new: Vec<T>) -> Option<ModelRc<T>> {
    put_by(current, new, |was, is| was == is)
}

/// As [`put`], with what "the same row" means given.
pub fn put_by<T: Clone + 'static>(
    current: ModelRc<T>,
    new: Vec<T>,
    same: impl Fn(&T, &T) -> bool,
) -> Option<ModelRc<T>> {
    let Some(kept) = current.as_any().downcast_ref::<VecModel<T>>() else {
        return Some(ModelRc::new(VecModel::from(new)));
    };
    let had = kept.row_count();
    for (at, row) in new.iter().enumerate().take(had) {
        if !kept.row_data(at).is_some_and(|was| same(&was, row)) {
            kept.set_row_data(at, row.clone());
        }
    }
    for at in (new.len()..had).rev() {
        kept.remove(at);
    }
    for row in new.into_iter().skip(had) {
        kept.push(row);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_kept_and_only_what_differs_is_written() {
        let list: ModelRc<i32> = ModelRc::new(VecModel::from(vec![1, 2, 3]));
        assert!(put(list.clone(), vec![1, 5]).is_none());
        assert_eq!(list.iter().collect::<Vec<_>>(), [1, 5]);
        assert!(put(list.clone(), vec![1, 5, 8, 9]).is_none());
        assert_eq!(list.iter().collect::<Vec<_>>(), [1, 5, 8, 9]);
        // A list that is not ours to change (the empty one a property starts with).
        let made = put(ModelRc::<i32>::default(), vec![4]).unwrap();
        assert_eq!(made.iter().collect::<Vec<_>>(), [4]);
    }
}
