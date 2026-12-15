use std::collections::VecDeque;

#[derive(Default)]
pub struct LazyExtends<T> {
    data: VecDeque<Box<dyn Iterator<Item = T>>>,
}

impl<Item> Extend<Item> for LazyExtends<Item> {
    fn extend<T: IntoIterator<Item = Item>>(&mut self, iter: T) {
        self.data.push_back(Box::new(iter.into_iter()))
    }
}

impl<T> Iterator for LazyExtends<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        match self.data.get(0) {
            Some(iter) => iter.next().or_else(|| self.next()),
            None if self.data.len() == 0 => None,
            None => {
                self.data.pop_front();
                self.next()
            }
        }
    }
}
