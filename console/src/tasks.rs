// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Runs the app's futures on its one thread. Each goes on when what it waits
//! for wakes it, which comes through the same channel as the keys.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::task::{Context, Wake, Waker};

use cbb_desk::Later;
use cbb_desk::guard::guarded;
use cbb_desk::model::Spawn;

use crate::Said;

pub struct Tasks {
    says: Sender<Said>,
    last: Cell<u64>,
    all: RefCell<HashMap<u64, Later<()>>>,
}

struct Wakes {
    task: u64,
    says: Sender<Said>,
}

impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        // Nobody hears it once the app is closed.
        _ = self.says.send(Said::Woke(self.task));
    }
}

impl Tasks {
    pub fn new(says: Sender<Said>) -> Tasks {
        Tasks { says, last: Cell::default(), all: RefCell::default() }
    }

    /// What the app gives its futures to. One begins after what runs now.
    pub fn spawn(self: &Rc<Tasks>) -> Spawn {
        let tasks = self.clone();
        Box::new(move |future| {
            let task = tasks.last.get() + 1;
            tasks.last.set(task);
            tasks.all.borrow_mut().insert(task, Box::pin(guarded(future)));
            _ = tasks.says.send(Said::Woke(task));
        })
    }

    pub fn goes_on(&self, task: u64) {
        let Some(mut future) = self.all.borrow_mut().remove(&task) else { return };
        let waker = Waker::from(Arc::new(Wakes { task, says: self.says.clone() }));
        if future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending() {
            self.all.borrow_mut().insert(task, future);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use futures_channel::oneshot;

    use super::*;

    #[test]
    fn a_task_goes_on_when_it_is_woken() {
        let (says, heard) = channel();
        let tasks = Rc::new(Tasks::new(says));
        let (tell, told) = oneshot::channel::<u8>();
        let done = Rc::new(Cell::new(0));
        let sets = done.clone();
        tasks.spawn()(Box::pin(async move { sets.set(told.await.unwrap_or(9)) }));
        // It begins after what runs now.
        let Ok(Said::Woke(task)) = heard.try_recv() else { panic!("it does not begin") };
        tasks.goes_on(task);
        assert_eq!((done.get(), heard.try_recv().is_err()), (0, true));
        // Another thread has the answer.
        std::thread::spawn(move || tell.send(7)).join().unwrap().unwrap();
        let Ok(Said::Woke(again)) = heard.recv() else { panic!("nothing woke it") };
        assert_eq!(again, task);
        tasks.goes_on(task);
        assert_eq!(done.get(), 7);
        assert!(tasks.all.borrow().is_empty());
        // Woken once more after its end, it is no more.
        tasks.goes_on(task);
    }
}
