#![forbid(unsafe_code)]

use std::collections::VecDeque;

#[derive(Default)]
pub struct MinQueue<T> {
    s1: VecDeque<(T, T)>,
    s2: VecDeque<(T, T)>,
}

impl<T: Clone + Ord> MinQueue<T> {
    // Создание нового объекта MinQueue
    pub fn new() -> Self {
        MinQueue {
            s1: VecDeque::new(),
            s2: VecDeque::new(),
        }
    }

    // Добавление нового элемента в очередь.
    //
    // Ожидаемое время работы: O(1)
    pub fn push(&mut self, new_element: T) {
        let minimum = if self.s1.is_empty() {
            new_element.clone()
        } else {
            std::cmp::min(new_element.clone(), self.s1.back().unwrap().1.clone())
        };
        self.s1.push_back((new_element, minimum));
    }

    // Извлечение элемента из очереди (удаление элемента из передней части).
    pub fn pop(&mut self) -> Option<T> {
        if self.s2.is_empty() {
            while !self.s1.is_empty() {
                let element = self.s1.pop_back().unwrap().0;
                let minimum = if self.s2.is_empty() {
                    element.clone()
                } else {
                    std::cmp::min(element.clone(), self.s2.back().unwrap().1.clone())
                };
                self.s2.push_back((element, minimum));
            }
        }

        if let Some(pair) = self.s2.pop_back() {
            Some(pair.0)
        } else {
            None
        }
    }

    // Получение элемента из передней части очереди, не удаляя его.
    pub fn front(&mut self) -> Option<&T> {
        if self.s2.is_empty() {
            while !self.s1.is_empty() {
                let element = self.s1.pop_back().unwrap().0;
                let minimum = if self.s2.is_empty() {
                    element.clone()
                } else {
                    std::cmp::min(element.clone(), self.s2.back().unwrap().1.clone())
                };
                self.s2.push_back((element, minimum));
            }
        }

        if let Some(pair) = self.s2.back() {
            Some(&pair.0)
        } else {
            None
        }
    }

    // Получение минимального элемента из очереди.
    //
    // Ожидаемое время работы: O(1)
    pub fn min(&self) -> Option<&T> {
        if self.s1.is_empty() && self.s2.is_empty() {
            None
        } else if self.s1.is_empty() {
            if let Some(pair) = self.s2.back() {
                Some(&pair.1)
            } else {
                None
            }
        } else if self.s2.is_empty() {
            if let Some(pair) = self.s1.back() {
                Some(&pair.1)
            } else {
                None
            }
        } else {
            Some(std::cmp::min(
                &self.s1.back().unwrap().1,
                &self.s2.back().unwrap().1,
            ))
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
