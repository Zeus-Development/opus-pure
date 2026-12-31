// VIPER-PATCH(one-panic-location): a module of Viper's.
//! Indexing and `clamp` through one function each, so that all their uses
//! share one panic location.
//!
//! Every plain `s[i]` that can panic has a `core::panic::Location` of its own.
//! It holds a pointer to the file's name, which a position-independent program
//! relocates at load: memory that each process writes and none can share,
//! whether or not it ever decodes. The checks and the panics are those of the
//! plain expressions, with no unsafe code. What changes is that a panic names
//! this file's line, not the caller's. Viper loses nothing by it: it catches a
//! panic of the decoder and refuses the packet.

use std::slice::SliceIndex;

/// Bounds-checked indexing, by a position or a range.
pub(crate) trait At<T> {
    /// `&self[at]`. Panics as it does.
    fn at<I: SliceIndex<[T]>>(&self, at: I) -> &I::Output;

    /// `&mut self[at]`. Panics as it does.
    fn at_mut<I: SliceIndex<[T]>>(&mut self, at: I) -> &mut I::Output;
}

impl<T> At<T> for [T] {
    #[inline(always)]
    fn at<I: SliceIndex<[T]>>(&self, at: I) -> &I::Output {
        &self[at]
    }

    #[inline(always)]
    fn at_mut<I: SliceIndex<[T]>>(&mut self, at: I) -> &mut I::Output {
        &mut self[at]
    }
}

/// `Ord::clamp`.
pub(crate) trait Clamped: Ord + Sized {
    /// `self.clamp(min, max)`. Panics as it does.
    #[inline(always)]
    fn clamped(self, min: Self, max: Self) -> Self {
        self.clamp(min, max)
    }
}

impl<T: Ord> Clamped for T {}

#[cfg(test)]
mod tests {
    use super::{At, Clamped};
    use std::cell::RefCell;
    use std::panic::{UnwindSafe, catch_unwind, set_hook, take_hook};

    thread_local! {
        static LAST: RefCell<Option<(String, u32)>> = const { RefCell::new(None) };
    }

    /// Where `f` panics.
    fn site(f: impl FnOnce() + UnwindSafe) -> (String, u32) {
        assert!(catch_unwind(f).is_err(), "no panic");
        LAST.with(|last| last.borrow_mut().take())
            .expect("the hook ran")
    }

    #[test]
    fn every_use_checks_its_bounds_and_shares_one_location() {
        let hook = take_hook();
        set_hook(Box::new(|info| {
            let place = info.location().map(|l| (l.file().to_owned(), l.line()));
            LAST.with(|last| *last.borrow_mut() = place);
        }));
        let (three, five) = ([1u8, 2, 3], vec![0i32; 5]);
        let position = site(|| _ = three.at(3));
        let others = [site(|| _ = five.at(9)), site(|| _ = five.at(4..6))];
        let clamps = [site(|| _ = 1.clamped(2, 0)), site(|| _ = 7u8.clamped(9, 8))];
        set_hook(hook);
        assert!(position.0.ends_with("one_site.rs"), "{position:?}");
        assert_eq!(others, [position.clone(), position]);
        assert_eq!(clamps[0], clamps[1]);
    }

    #[test]
    fn in_bounds_they_are_the_plain_expressions() {
        let mut v = [1, 2, 3, 4];
        let last = *v.at(3);
        *v.at_mut(0) += last;
        v.at_mut(1..3).fill(9);
        assert_eq!((v, v.at(2..)), ([5, 9, 9, 4], &[9, 4][..]));
        assert_eq!((5.clamped(0, 3), (-5).clamped(0, 3)), (3, 0));
    }
}
