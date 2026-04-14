pub struct MyType {
    value: u8,
}

impl MyType {
    pub fn new() -> Self {
        Self { value: 0 }
    }

    pub fn set_value(&mut self, value: u8) {
        self.value = value;
    }

    pub fn value(&self) -> u8 {
        self.value
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn hello_world() {
        assert_eq!(1 + 1, 2);
    }
}
