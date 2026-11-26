#[cxx::bridge(namespace = "mcrl2::data")]
pub mod ffi {

    /// A helper struct for a single substitution entry, where `lhs` is a
    /// data::variable and `rhs` the data::data_expression replacing it.
    struct assignment_pair {
        pub lhs: *const _aterm,
        pub rhs: *const _aterm,
    }

    /// The strategy of an mCRL2 data rewriter, bound to `data::rewrite_strategy`.
    ///
    /// mCRL2 only declares the compiling strategies when the compiling rewriter
    /// is enabled, which shifts the value of `jitty_prover`. Hence the explicit
    /// discriminants, and the two declarations of [RewriteStrategy::JittyProver].
    #[cxx_name = "rewrite_strategy"]
    #[repr(i32)]
    enum RewriteStrategy {
        /// The just-in-time rewriter, `jitty` in mCRL2.
        #[cxx_name = "jitty"]
        Jitty = 0,
        /// The compiling just-in-time rewriter, `jittyc` in mCRL2.
        #[cfg(feature = "jittyc")]
        #[cxx_name = "jitty_compiling"]
        JittyCompiling = 1,
        /// The just-in-time rewriter with a prover for conditions, `jittyp` in mCRL2.
        #[cfg(feature = "jittyc")]
        #[cxx_name = "jitty_prover"]
        JittyProver = 2,
        /// The just-in-time rewriter with a prover for conditions, `jittyp` in mCRL2.
        #[cfg(not(feature = "jittyc"))]
        #[cxx_name = "jitty_prover"]
        JittyProver = 1,
        /// The compiling just-in-time rewriter with a prover, `jittycp` in mCRL2.
        #[cfg(feature = "jittyc")]
        #[cxx_name = "jitty_compiling_prover"]
        JittyCompilingProver = 3,
    }

    unsafe extern "C++" {
        include!("mcrl2-sys/cpp/data.h");
        include!("mcrl2-sys/cpp/pbes.h");
        include!("mcrl2-sys/cpp/exception.h");

        type data_specification;

        /// Defined by mCRL2 itself, so cxx only checks the declaration above.
        #[cxx_name = "rewrite_strategy"]
        type RewriteStrategy;

        /// Creates a data specification from the given string.
        fn mcrl2_data_specification_from_string(input: &str) -> UniquePtr<data_specification>;

        #[namespace = "mcrl2::data::detail"]
        type RewriterJitty;

        #[cfg(feature = "jittyc")]
        #[namespace = "mcrl2::data::detail"]
        type RewriterCompilingJitty;

        /// Creates a jitty rewriter from the given data specification.
        fn mcrl2_create_rewriter_jitty(data_spec: &data_specification) -> UniquePtr<RewriterJitty>;

        /// Sets the `MCRL2_COMPILEREWRITER` environment variable, which every
        /// compiling rewriter reads, to `compile_script` unless it is already
        /// set. Call it before other threads start: setenv is not thread safe.
        /// See [crate::COMPILE_REWRITER_SCRIPT].
        #[cfg(feature = "jittyc")]
        fn mcrl2_data_set_compile_rewriter_script(compile_script: &str);

        /// Creates a compiling rewriter from the given data specification.
        ///
        /// `compile_script` is the script that compiles the generated rewriter;
        /// it is used unless the `MCRL2_COMPILEREWRITER` environment variable is
        /// set. See [crate::COMPILE_REWRITER_SCRIPT].
        #[cfg(feature = "jittyc")]
        fn mcrl2_create_rewriter_jittyc(
            data_spec: &data_specification,
            compile_script: &str,
        ) -> Result<UniquePtr<RewriterCompilingJitty>>;

        /// Rewrites the closed data expression `term` to normal form with the jitty rewriter.
        fn mcrl2_rewriter_jitty_rewrite(rewriter: Pin<&mut RewriterJitty>, term: &_aterm) -> UniquePtr<aterm>;

        /// Rewrites the closed data expression `term` to normal form with the compiling rewriter.
        #[cfg(feature = "jittyc")]
        fn mcrl2_rewriter_jittyc_rewrite(rewriter: Pin<&mut RewriterCompilingJitty>, term: &_aterm)
        -> UniquePtr<aterm>;

        #[namespace = "atermpp::detail"]
        type _aterm = crate::atermpp::ffi::_aterm;

        #[namespace = "atermpp"]
        type aterm = crate::atermpp::ffi::aterm;

        /// Replace variables in the given data expression according to the given substitution sigma.
        fn mcrl2_data_expression_replace_variables(input: &_aterm, sigma: &Vec<assignment_pair>) -> UniquePtr<aterm>;

        /// Replace data variables in a PBES expression according to the given
        /// substitution sigma.
        ///
        /// This lives in the PBES library, but is declared here so that both
        /// substitution functions take the same `assignment_pair`: cxx emits a
        /// shared struct per bridge module, so declaring it in `src/pbes.rs`
        /// would force a second Rust type that no `Vec` can be converted to.
        #[namespace = "mcrl2::pbes_system"]
        fn mcrl2_pbes_expression_replace_variables(input: &_aterm, sigma: &Vec<assignment_pair>) -> UniquePtr<aterm>;

        // Recognizers for the various variants of data expressions.
        fn mcrl2_data_expression_is_variable(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_application(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_abstraction(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_binder_exists(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_binder_forall(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_binder_lambda(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_binder_set_comp(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_binder_bag_comp(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_binder_untyped_set_bag_comp(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_function_symbol(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_where_clause(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_machine_number(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_untyped_identifier(input: &_aterm) -> bool;
        fn mcrl2_data_expression_is_data_expression(input: &_aterm) -> bool;

        /// Recursively strips the internal rewriter-only `OpId(name, sort, index)` markers from a
        /// term.
        fn mcrl2_data_expression_remove_index(input: &_aterm) -> UniquePtr<aterm>;

        fn mcrl2_is_data_sort_expression(input: &_aterm) -> bool;

        fn mcrl2_data_expression_to_string(input: &_aterm) -> String;
        fn mcrl2_sort_expression_to_string(input: &_aterm) -> String;

        /// Returns the user-defined sorts of the data specification as an aterm_list.
        fn mcrl2_data_specification_user_defined_sorts(spec: &data_specification) -> UniquePtr<aterm>;
        /// Returns the user-defined aliases of the data specification as an aterm_list.
        fn mcrl2_data_specification_user_defined_aliases(spec: &data_specification) -> UniquePtr<aterm>;
        /// Returns the user-defined constructors of the data specification as an aterm_list.
        fn mcrl2_data_specification_user_defined_constructors(spec: &data_specification) -> UniquePtr<aterm>;
        /// Returns the user-defined mappings of the data specification as an aterm_list.
        fn mcrl2_data_specification_user_defined_mappings(spec: &data_specification) -> UniquePtr<aterm>;
        /// Returns the user-defined equations of the data specification as an aterm_list.
        fn mcrl2_data_specification_user_defined_equations(spec: &data_specification) -> UniquePtr<aterm>;

        /// Parses and type checks a variable declaration list (e.g. `"w: Nat; v: Bool;"`)
        /// against `spec`, returning the parsed variables as a variable_list aterm.
        fn mcrl2_data_parse_variables(text: &str, spec: &data_specification) -> Result<UniquePtr<aterm>>;

        /// Parses and type checks a data expression against `spec`, with
        /// `variables` in scope, returning the parsed expression as a
        /// data_expression aterm.
        fn mcrl2_data_parse_data_expression(
            text: &str,
            variables: &_aterm,
            spec: &data_specification,
        ) -> Result<UniquePtr<aterm>>;
    }
}
