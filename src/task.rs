use core::fmt::Debug;

use extern_trait::extern_trait;

/// TODO
#[extern_trait(pub(crate) TaskPtr)]
pub trait Task: Debug {}
