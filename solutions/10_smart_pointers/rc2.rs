//! # rc2 — Trees with `Weak<T>` parent pointers (no leaks!) ★
//!
//! Reference solution.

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
        Rc::new(Self {
            value: value.to_string(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    pub fn add_child(parent: &Rc<Self>, child: &Rc<Self>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(Rc::clone(child));
    }

    pub fn path_to_root(node: &Rc<Self>) -> Vec<String> {
        let mut path = Vec::new();
        let mut current = Some(Rc::clone(node));
        while let Some(n) = current {
            path.push(n.value.clone());
            current = n.parent.borrow().upgrade();
        }
        path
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
