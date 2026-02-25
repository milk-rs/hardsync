use extern_trait::extern_trait;

#[extern_trait(pub(crate) RawOpsProxy)]
pub trait RawOps {
    fn disable_local_interrupts();
    fn enable_local_interrupts();
    fn is_local_interrupts_enabled() -> bool;

    fn disable_preemption();
    fn enable_preemption();
    fn get_preemption_count() -> usize;
}
