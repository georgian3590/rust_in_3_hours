//! # rc2 — Trees with `Weak<T>` parent pointers (no leaks!) ★
//!
//! Build a tree node where:
//! - Parents OWN children via `Vec<Rc<Node>>`.
//! - Children refer back to their parent via `Weak<Node>` (so there is NO cycle).
//!
//! Implement `Node::new`, `add_child`, and `path_to_root`.
//! The tests check `Rc::strong_count`, `Rc::weak_count`, AND verify with a
//! `Weak` probe that dropping the root actually frees every descendant!

use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
pub struct Node {
    pub value: String,
    pub parent: RefCell<Weak<Node>>,
    pub children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    pub fn new(value: &str) -> Rc<Self> {
        todo!()
    }

    /// Attach `child` under `parent`:
    /// 1. Set `child.parent` to a `Weak` pointing at `parent`.
    /// 2. Push a strong `Rc` clone of `child` into `parent.children`.
    pub fn add_child(parent: &Rc<Self>, child: &Rc<Self>) {
        todo!()
    }

    /// Walk upward via `Weak::upgrade` and return node values from `self`
    /// up to the root (inclusive).
    /// e.g. `leaf.path_to_root() == ["leaf", "mid", "root"]`.
    pub fn path_to_root(node: &Rc<Self>) -> Vec<String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_links_and_counts() {
        let root = Node::new("root");
        let mid = Node::new("mid");
        let leaf = Node::new("leaf");

        assert_eq!(Rc::strong_count(&root), 1);
        assert_eq!(Rc::weak_count(&root), 0);

        Node::add_child(&root, &mid);
        Node::add_child(&mid, &leaf);

        assert_eq!(Rc::strong_count(&root), 1);
        assert_eq!(Rc::weak_count(&root), 1);
        assert_eq!(Rc::strong_count(&mid), 2); // local `mid` + `root.children`
        assert_eq!(Rc::weak_count(&mid), 1);

        assert_eq!(Node::path_to_root(&leaf), vec!["leaf", "mid", "root"]);
        assert_eq!(Node::path_to_root(&root), vec!["root"]);
    }

    #[test]
    fn dropping_root_frees_entire_tree() {
        let leaf_probe: Weak<Node>;
        {
            let root = Node::new("root");
            let child = Node::new("child");
            let leaf = Node::new("leaf");
            leaf_probe = Rc::downgrade(&leaf);
            Node::add_child(&root, &child);
            Node::add_child(&child, &leaf);
            assert!(leaf_probe.upgrade().is_some());
        }
        // If parent pointers were `Rc` instead of `Weak`, this would be `Some` (leak)!
        assert!(leaf_probe.upgrade().is_none());
    }
}
