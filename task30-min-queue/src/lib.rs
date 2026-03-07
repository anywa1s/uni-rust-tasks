#![forbid(unsafe_code)]

use std::collections::VecDeque;

#[derive(Default)]
struct MinStack<T> {
    data: VecDeque<(T, T)>,
}

impl<T: Clone + Ord> MinStack<T> {
    fn new() -> Self {
        MinStack {
            data: VecDeque::new(),
        }
    }

    fn push(&mut self, new_element: T) {
        let minimum = if let Some((_, min)) = self.data.back() {
            new_element.clone().min(min.clone())
        } else {
            new_element.clone()
        };

        self.data.push_back((new_element, minimum));
    }

    fn pop(&mut self) -> Option<T> {
        self.data.pop_back().map(|(value, _)| value)
    }

    fn top(&self) -> Option<&T> {
        self.data.back().map(|(value, _)| value)
    }

    fn min(&self) -> Option<&T> {
        self.data.back().map(|(_, min)| min)
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

#[derive(Default)]
pub struct MinQueue<T> {
    s1: MinStack<T>,
    s2: MinStack<T>,
}

impl<T: Clone + Ord> MinQueue<T> {
    // Создание нового объекта MinQueue
    pub fn new() -> Self {
        MinQueue {
            s1: MinStack::new(),
            s2: MinStack::new(),
        }
    }

    // Добавление нового элемента в очередь.
    //
    // Ожидаемое время работы: O(1)
    pub fn push(&mut self, new_element: T) {
        self.s1.push(new_element);
    }

    // Извлечение элемента из очереди (удаление элемента из передней части).
    pub fn pop(&mut self) -> Option<T> {
        if self.s2.is_empty() {
            while let Some(element) = self.s1.pop() {
                self.s2.push(element);
            }
        }
        self.s2.pop()
    }

    // Получение элемента из передней части очереди, не удаляя его.
    pub fn front(&mut self) -> Option<&T> {
        if self.s2.is_empty() {
            while let Some(element) = self.s1.pop() {
                self.s2.push(element);
            }
        }
        self.s2.top()
    }

    // Получение минимального элемента из очереди.
    //
    // Ожидаемое время работы: O(1)
    pub fn min(&self) -> Option<&T> {
        match (self.s1.min(), self.s2.min()) {
            (None, None) => None,
            (Some(min), None) => Some(min),
            (None, Some(min)) => Some(min),
            (Some(min1), Some(min2)) => Some(min1.min(min2)),
        }
    }

    // Возвращение количества элементов в очереди.
    //
    // Ожидаемое время работы: O(1)
    pub fn len(&self) -> usize {
        self.s1.len() + self.s2.len()
    }

    // Проверка, пуста ли очередь.
    //
    // Ожидаемое время работы: O(1)
    pub fn is_empty(&self) -> bool {
        self.s1.is_empty() && self.s2.is_empty()
    }
}
