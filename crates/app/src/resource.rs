pub trait Resource: std::any::Any {
    fn as_any(&self) -> &dyn std::any::Any;
}

impl<T: std::any::Any> Resource for T {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
