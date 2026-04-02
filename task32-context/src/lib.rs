#![forbid(unsafe_code)]

use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Default)]
pub struct Context {
    values: HashMap<String, Box<dyn Any>>,
    singletons: HashMap<TypeId, Box<dyn Any>>,
}

impl Context {
    pub fn new() -> Self {
        Self {
            values: HashMap::new(),
            singletons: HashMap::new(),
        }
    }

    // fn insert(&mut self, key: ..., obj: ...);
    pub fn insert<T: Any, K: Into<String>>(&mut self, key: K, value: T) {
        self.values.insert(key.into(), Box::new(value));
    }

    // fn get(&self, key: ...);
    pub fn get<T: Any>(&self, key: &str) -> &T {
        let value = self.values.get(key).expect("Ключа не существует");
        value.downcast_ref::<T>().expect("Типы не совпадают")
    }

    // fn insert_singletone(&mut self, obj: ...);
    pub fn insert_singletone<T: Any>(&mut self, obj: T) {
        self.singletons.insert(TypeId::of::<T>(), Box::new(obj));
    }

    // fn get_singletone(&self);
    pub fn get_singletone<T: Any>(&self) -> &T {
        let obj = self
            .singletons
            .get(&TypeId::of::<T>())
            .expect("Объект этого типа не найден");
        obj.downcast_ref::<T>().expect("Типы не совпадают")
    }
}
