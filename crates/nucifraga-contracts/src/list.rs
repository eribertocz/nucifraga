//! Lists, which always have a maximum (CON-1.5).

use std::collections::BTreeSet;

use crate::{Json, Refusal, Shape};

/// A list with as many items as its limits say, both included.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct List<T, const LEAST: usize, const MOST: usize>(Vec<T>);

impl<T, const LEAST: usize, const MOST: usize> List<T, LEAST, MOST> {
    /// # Errors
    ///
    /// It has fewer or more items than its limits.
    pub fn new(items: Vec<T>) -> Result<Self, Refusal> {
        if items.len() < LEAST {
            Err(Refusal::here("minItems"))
        } else if items.len() > MOST {
            Err(Refusal::here("maxItems"))
        } else {
            Ok(Self(items))
        }
    }

    /// Its items, in their order.
    pub fn items(&self) -> &[T] {
        &self.0
    }
}

impl<T: Shape, const LEAST: usize, const MOST: usize> Shape for List<T, LEAST, MOST> {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let Json::List(items) = json else {
            return Err(Refusal::here("type"));
        };
        // The limits first: a list too long is not read item by item.
        let List(items) = List::<Json, LEAST, MOST>::new(items)?;
        let items = items.into_iter().enumerate().map(|(at, item)| {
            T::from_json(item).map_err(|refusal| refusal.inside(&at.to_string()))
        });
        items.collect::<Result<_, _>>().map(Self)
    }

    fn to_json(&self) -> Json {
        Json::List(self.0.iter().map(Shape::to_json).collect())
    }
}

/// A list in which no item is twice.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DistinctList<T, const LEAST: usize, const MOST: usize>(List<T, LEAST, MOST>);

impl<T: Ord, const LEAST: usize, const MOST: usize> DistinctList<T, LEAST, MOST> {
    /// # Errors
    ///
    /// It has fewer or more items than its limits, or one is twice.
    pub fn new(items: Vec<T>) -> Result<Self, Refusal> {
        Self::of_list(List::new(items)?)
    }

    /// Its items, in their order.
    pub fn items(&self) -> &[T] {
        self.0.items()
    }

    fn of_list(list: List<T, LEAST, MOST>) -> Result<Self, Refusal> {
        let mut seen = BTreeSet::new();
        if list.items().iter().all(|item| seen.insert(item)) {
            Ok(Self(list))
        } else {
            Err(Refusal::here("uniqueItems"))
        }
    }
}

impl<T: Shape + Ord, const LEAST: usize, const MOST: usize> Shape for DistinctList<T, LEAST, MOST> {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        Self::of_list(List::from_json(json)?)
    }

    fn to_json(&self) -> Json {
        self.0.to_json()
    }
}
