pub fn Effect_Unsafe_unsafePerformEffect(action: UnknownType) -> UnknownType {
    let _pure = purust_core::fast_exn::PureBoundaryGuard::enter();
    action.unwrap_func1()(Value::Unit)
}
