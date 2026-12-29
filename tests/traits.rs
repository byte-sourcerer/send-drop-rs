use send_drop::SendDrop;
use std::cell::Cell;
use std::mem::{ManuallyDrop, MaybeUninit};
use std::rc::Rc;
use std::sync::MutexGuard;

fn check<T: ?Sized + SendDrop>() {}

#[test]
fn send_implies_send_drop() {
    fn generic<T: Send + ?Sized>() {
        check::<T>();
    }
    generic::<Cell<u8>>();
    generic::<dyn Send>();
    check::<ManuallyDrop<u32>>();
}

#[test]
fn opaque_or_borrowed_values() {
    check::<ManuallyDrop<Rc<u8>>>();
    check::<MaybeUninit<Rc<u8>>>();
    check::<&Cell<u8>>();
    check::<&mut MutexGuard<'_, u8>>();
}

#[test]
fn structural_drop() {
    type Value = ManuallyDrop<Rc<u8>>;
    check::<Option<Result<Value, Value>>>();
    check::<(Value, Value)>();
    check::<[Value; 3]>();
    check::<[Value]>();
    #[cfg(feature = "alloc")]
    check::<Box<[Vec<Value>]>>();
}
