#[cxx::bridge(namespace = "mcrl2::lps")]
pub mod ffi {
    unsafe extern "C++" {
        include!("mcrl2-sys/cpp/lps.h");
        include!("mcrl2-sys/cpp/exception.h");

        type stochastic_specification;

        type stochastic_action_summand;

        type stochastic_process_initializer;

        type learn_successors_context;

        #[namespace = "atermpp::detail"]
        type _aterm = crate::atermpp::ffi::_aterm;

        /// Bundles a preprocessed specification with the constant substitution
        /// produced by replace_constants_by_variables.
        type preprocessed_specification;

        /// Loads an LPS from a binary file.
        fn mcrl2_lps_load_from_lps_file(filename: &str) -> Result<UniquePtr<stochastic_specification>>;

        /// Loads an LPS from a textual mCRL2 process specification file.
        fn mcrl2_lps_load_from_text_file(filename: &str) -> Result<UniquePtr<stochastic_specification>>;

        /// Preprocess the LPS in a way that is suitable for symbolic exploration.
        /// Each preprocessing step can be enabled individually.
        fn mcrl2_lps_preprocess_symbolic_exploration(
            lps: &stochastic_specification,
            instantiate_global_variables: bool,
            order_summand_variables: bool,
            resolve_name_clashes: bool,
            one_point_rule_rewrite: bool,
            replace_constants_by_variables: bool,
        ) -> Result<UniquePtr<preprocessed_specification>>;

        /// Returns a copy of the preprocessed specification.
        fn mcrl2_preprocessed_specification_spec(
            pp: &preprocessed_specification,
        ) -> UniquePtr<stochastic_specification>;

        /// Returns the constant substitution (an assignment_list) captured
        /// during preprocessing; empty when replace_constants_by_variables was
        /// not applied.
        fn mcrl2_preprocessed_specification_constant_assignments(pp: &preprocessed_specification) -> *const _aterm;

        fn mcrl2_lps_num_of_action_summands(lps: &stochastic_specification) -> usize;

        fn mcrl2_lps_action_summand(
            lps: &stochastic_specification,
            index: usize,
        ) -> Result<UniquePtr<stochastic_action_summand>>;

        fn mcrl2_lps_process_initializer(
            lps: &stochastic_specification,
        ) -> Result<UniquePtr<stochastic_process_initializer>>;

        /// Returns a copy of the LPS's data specification.
        fn mcrl2_lps_data_specification(spec: &stochastic_specification) -> UniquePtr<data_specification>;

        /// Pretty-prints a multi-action term using the mCRL2 pretty printer.
        fn mcrl2_lps_multi_action_to_string(input: &_aterm) -> String;

        /// Returns the address of the tau (empty) multi-action term. The
        /// pointer is backed by a static and remains valid for the process
        /// lifetime.
        fn mcrl2_lps_tau_multi_action() -> *const _aterm;

        fn mcrl2_lps_action_summand_condition(summand: &stochastic_action_summand) -> *const _aterm;

        fn mcrl2_lps_action_summand_multi_action(summand: &stochastic_action_summand) -> *const _aterm;

        fn mcrl2_lps_action_summand_summation_variables(summand: &stochastic_action_summand) -> *const _aterm;

        fn mcrl2_lps_action_summand_assignments(summand: &stochastic_action_summand) -> *const _aterm;

        fn mcrl2_lps_process_parameters(lps: &stochastic_specification) -> *const _aterm;

        fn mcrl2_lps_process_initializer_expressions(init: &stochastic_process_initializer) -> *const _aterm;

        /// Creates a learn_successors_context containing a rewriter, substitution, and enumerator.
        ///
        /// The rewriter uses `strategy`. Returns an error when it cannot be created.
        fn mcrl2_lps_create_learn_successors_context(
            spec: &stochastic_specification,
            strategy: RewriteStrategy,
        ) -> Result<UniquePtr<learn_successors_context>>;

        #[namespace = "mcrl2::data"]
        type data_specification = crate::data::ffi::data_specification;

        #[namespace = "mcrl2::data"]
        #[cxx_name = "rewrite_strategy"]
        type RewriteStrategy = crate::data::ffi::RewriteStrategy;

        /// Creates a learn_successors_context from a data specification alone (used when no LPS is available).
        fn mcrl2_lps_create_learn_successors_context_from_data_spec(
            data_spec: &data_specification,
            strategy: RewriteStrategy,
        ) -> Result<UniquePtr<learn_successors_context>>;

        /// Assign variables in the context substitution (sigma). Returns an
        /// error when `variables` and `values` differ in length.
        fn mcrl2_lps_set_assignments(
            context: Pin<&mut learn_successors_context>,
            variables: &[*const _aterm],
            values: &[*const _aterm],
        ) -> Result<()>;

        /// Rewrites the expression under the context's current substitution
        /// (sigma) and returns the address of the resulting term. Used to
        /// normalise the initial state expressions, resolving any @rewr_var
        /// variables introduced by replace_constants_by_variables.
        unsafe fn mcrl2_lps_rewrite_under_sigma(
            context: Pin<&mut learn_successors_context>,
            expr: &_aterm,
        ) -> *const _aterm;

        /// Enumerate all solutions for the summand's condition under the given read parameter assignments.
        /// Calls the callback with the context pointer, a slice of next-state values, and a pointer to
        /// the rewritten multi-action term for each solution.
        ///
        /// # Safety
        /// The `&[*const _aterm]` slice and the `*const _aterm` multi-action
        /// pointer passed to `callback` are only valid for the duration of that
        /// call: the underlying terms are protected by the context solely while
        /// the callback runs. The callback must copy/protect anything it needs
        /// to keep, and must not retain the raw pointers past its return.
        unsafe fn mcrl2_lps_enumerate(
            context: Pin<&mut learn_successors_context>,
            condition: &_aterm,
            summation_variables: &_aterm,
            assignments: &_aterm,
            multi_action: &_aterm,
            callback_context: *mut u8,
            callback: unsafe fn(*mut u8, &[*const _aterm], *const _aterm),
        );

        /// Like `mcrl2_lps_enumerate`, but additionally passes the
        /// summation-variable solution slice to the callback for each solution.
        /// The solution can be cached and replayed via `mcrl2_lps_compute_successor`.
        ///
        /// # Safety
        ///
        /// As for `mcrl2_lps_enumerate`: every `&[*const _aterm]` slice and the
        /// `*const _aterm` multi-action pointer passed to `callback` are only
        /// valid for the duration of that call. The callback must copy/protect
        /// anything it needs to keep, and must not retain the raw pointers past
        /// its return.
        unsafe fn mcrl2_lps_enumerate_solutions(
            context: Pin<&mut learn_successors_context>,
            condition: &_aterm,
            summation_variables: &_aterm,
            assignments: &_aterm,
            multi_action: &_aterm,
            callback_context: *mut u8,
            callback: unsafe fn(*mut u8, &[*const _aterm], *const _aterm, &[*const _aterm]),
        );

        /// Recomputes the next-state values and multi-action for a cached
        /// summation-variable solution, without re-enumerating the condition.
        /// The current substitution is expected to already contain the
        /// read-parameter assignments of the source state.
        ///
        /// # Safety
        ///
        /// The `summation_values` terms must be alive (protected) for the
        /// duration of the call. As for `mcrl2_lps_enumerate`, the
        /// `&[*const _aterm]` slice and the `*const _aterm` multi-action pointer
        /// passed to `callback` are only valid for the duration of that call.
        unsafe fn mcrl2_lps_compute_successor(
            context: Pin<&mut learn_successors_context>,
            summation_variables: &_aterm,
            summation_values: &[*const _aterm],
            assignments: &_aterm,
            multi_action: &_aterm,
            callback_context: *mut u8,
            callback: unsafe fn(*mut u8, &[*const _aterm], *const _aterm),
        );
    }
}
