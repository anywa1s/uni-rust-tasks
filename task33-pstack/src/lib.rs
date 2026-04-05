#![forbid(unsafe_code)]

use std::rc::Rc;

pub struct PRef<T> {
    node: Rc<Node<T>>,
}

impl<T> std::ops::Deref for PRef<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.node.value
    }
}

impl<T> Clone for PRef<T> {
    fn clone(&self) -> Self {
        PRef {
            node: self.node.clone(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////

struct Node<T> {
    value: T,
    prev: Option<Rc<Node<T>>>,
}

pub struct PStack<T> {
    head: Option<Rc<Node<T>>>,
    len: usize,
}

impl<T> Default for PStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for PStack<T> {
    fn clone(&self) -> Self {
        PStack {
            head: self.head.clone(),
            len: self.len,
        }
    }
}

impl<T> PStack<T> {
    pub fn new() -> Self {
        PStack { head: None, len: 0 }
    }

    pub fn push(&self, value: T) -> Self {
        PStack {
            head: Some(Rc::new(Node {
                value,
                prev: self.head.clone(),
            })),
            len: self.len + 1,
        }
    }

    pub fn pop(&self) -> Option<(PRef<T>, Self)> {
        self.head.as_ref().map(|node| {
            (
                PRef { node: node.clone() },
                PStack {
                    head: node.prev.clone(),
                    len: self.len - 1,
                },
            )
        })
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = PRef<T>> {
        PStackIterator {
            current: self.head.clone(),
        }
    }
}

struct PStackIterator<T> {
    current: Option<Rc<Node<T>>>,
}

impl<T> Iterator for PStackIterator<T> {
    type Item = PRef<T>;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.current.as_ref()?.clone();
        self.current = node.prev.clone();
        Some(PRef { node })
    }
}
