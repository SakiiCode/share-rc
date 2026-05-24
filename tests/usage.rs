use std::{
    pin::pin,
    rc::Rc,
    task::{Context, Poll},
};

use share_rc::share;

#[test]
fn test_async() {
    let some_rc = Rc::new(1);
    let future = share!(async { 5 + *take!(some_rc.clone()) });

    let waker = futures::task::noop_waker();
    let mut cx = Context::from_waker(&waker);

    let result = pin!(future).poll(&mut cx);

    assert_eq!(result, Poll::Ready(6));
}

#[test]
fn test_closure() {
    let some_rc = Rc::new(1);
    let some_vec = vec![1, 2, 3];

    let value = some_rc.clone();
    let result: Vec<i32> = some_vec.iter().map(|x| x + *value).collect();

    assert_eq!(result, vec![2, 3, 4]);
}

#[test]
fn test_async_closure() {
    let some_rc = Rc::new(1);
    let future = share!(async |x| { x + *take!(some_rc.clone()) });

    let waker = futures::task::noop_waker();
    let mut cx = Context::from_waker(&waker);

    let future = async { future(5).await };
    let result = pin!(future).poll(&mut cx);

    assert_eq!(result, Poll::Ready(6));
}
