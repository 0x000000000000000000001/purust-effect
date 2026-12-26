pub fn Effect_Unsafe_unsafePerformEffect(action: UnknownType) -> UnknownType {
    struct ArenaPause;
    impl Drop for ArenaPause {
        #[inline(always)]
        fn drop(&mut self) { purust_core::resume_phase_arena(); }
    }
    purust_core::pause_phase_arena();
    let _arena_pause = ArenaPause;
    let _pure = purust_core::fast_exn::PureBoundaryGuard::enter();
    action.unwrap_func1()(Value::Unit)
}
