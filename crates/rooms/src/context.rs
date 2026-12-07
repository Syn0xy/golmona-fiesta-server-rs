use game::context::GolmonaFiestaContext;

pub trait RoomContext<E> {
    fn on_event(&mut self, event: &E);
}

impl<E> RoomContext<E> for GolmonaFiestaContext {
    fn on_event(&mut self, event: &E) {
        let _ = event;
    }
}
