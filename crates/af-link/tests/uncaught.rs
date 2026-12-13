//! A panic outside `catch` goes to the shell's `set_uncaught`, once; one
//! inside it does not (V16.3.4, #920). A test binary of its own: the hook
//! and what hears it are the process's.

use std::sync::Mutex;

use af_link::panics::{Caught, catch, set_uncaught};

static HEARD: Mutex<Vec<Caught>> = Mutex::new(Vec::new());

#[test]
fn a_panic_outside_catch_is_heard_once_and_one_inside_is_not() {
    set_uncaught(|caught| HEARD.lock().unwrap().push(caught.clone()));
    let caught = catch(|| -> u32 { panic!("inside") }).unwrap_err();
    assert_eq!(caught.message.as_deref(), Some("inside"));
    let ended = std::thread::spawn(|| panic!("a thread of its own")).join();
    assert!(ended.is_err());
    let text = String::from("what the case says");
    let ended = std::thread::spawn(move || panic!("{text}")).join();
    assert!(ended.is_err());
    let heard = HEARD.lock().unwrap().clone();
    assert_eq!(heard.len(), 2, "{heard:?}");
    assert_eq!(heard[0].message.as_deref(), Some("a thread of its own"));
    assert!(
        heard[0]
            .at
            .as_deref()
            .is_some_and(|at| at.contains("uncaught.rs:")),
        "{heard:?}"
    );
    assert_eq!(heard[1].message, None);
}
