use std::fmt::Display;

#[derive(Clone, Debug)]
pub struct Report<T> {
    data: Vec<(String, T)>,
}

impl<T: Clone> Report<T> {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn update(&mut self, name: &str, value: T) {
        for (_, cell) in self.data.iter_mut().enumerate() {
            if cell.0 == name {
                cell.1 = value;
                return;
            }
        }
        self.data.push((name.to_owned(), value.clone()));
    }
}

impl<T> Default for Report<T> {
    fn default() -> Self {
        Report { data: Vec::new() }
    }
}

impl<T: Display> Display for Report<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (name, value) in self.data.iter() {
            write!(f, "{}: {}\n", name, value)?;
        }
        write!(f, "")
    }
}
