//! The plan reads the one attack-class table for the command that proves each
//! class; see `cmd::attack`. A missing class has no step.

pub use crate::cmd::attack::lookup as template;
