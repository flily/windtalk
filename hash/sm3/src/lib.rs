
mod consts;

pub mod spec;
pub use spec::SM3State;

pub fn new() -> SM3State {
    SM3State::new()
}

pub mod opt;
pub use opt::SM3State as SM3OptState;

pub fn new_opt() -> SM3OptState {
    SM3OptState::new()
}

#[cfg(test)]
mod test_vectors;
