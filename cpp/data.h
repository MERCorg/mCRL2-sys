/// Wrapper around the data library of the mCRL2 toolset.

#ifndef MCRL2_SYS_CPP_DATA_H
#define MCRL2_SYS_CPP_DATA_H

#include "mcrl2/atermpp/aterm.h"
#include "mcrl2/atermpp/aterm_string.h"
#include "mcrl2/data/data_expression.h"
#include "mcrl2/data/data_specification.h"
#include "mcrl2/data/detail/io.h"
#include "mcrl2/data/detail/rewrite/jitty.h"
#include "mcrl2/data/parse.h"
#include "mcrl2/data/rewriter.h"
#include "mcrl2/data/rewrite_strategy.h"
#include "mcrl2/data/sort_expression.h"
#include "mcrl2/data/variable.h"

#ifdef MCRL2_ENABLE_JITTYC
#include "mcrl2/data/detail/rewrite/jittyc.h"
#endif // MCRL2_ENABLE_JITTYC

#include "mcrl2-sys/cpp/assert.h"
#include "mcrl2-sys/cpp/atermpp.h"

#include "rust/cxx.h"

namespace mcrl2::data
{

// Forward declaration
struct assignment_pair;

/// Creates a data rewriter for \p specification that uses \p strategy. Throws
/// when the rewriter cannot be created, for example when the compiling rewriter
/// fails to compile its generated code.
///
/// The contexts that rewrite do not use it directly, but each take a clone, see
/// mcrl2_data_clone_rewriter. A clone of a compiling rewriter shares its compiled
/// code, so that is generated and compiled only once.
inline
std::unique_ptr<rewriter> mcrl2_data_create_rewriter(const data_specification& specification, rewrite_strategy strategy)
{
  return std::make_unique<rewriter>(specification, strategy);
}

/// Returns a copy of \p rewriter with its own internal state, for use by the
/// calling thread only. This is how the mCRL2 explorer gives every thread its
/// own rewriter: one rewriter cannot be used in parallel, but several threads
/// may clone the same rewriter at the same time.
///
/// mCRL2 declares clone() as non-const, but it only copies the rewriter.
inline
rewriter mcrl2_data_clone_rewriter(const rewriter& rewriter)
{
  data::rewriter result = const_cast<data::rewriter&>(rewriter).clone();
  result.thread_initialise();
  return result;
}

inline
std::unique_ptr<data_specification> mcrl2_data_specification_from_string(rust::Str input)
{
  return std::make_unique<data_specification>(parse_data_specification(std::string(input)));
}

inline
std::unique_ptr<detail::RewriterJitty> mcrl2_create_rewriter_jitty(const data::data_specification& specification)
{
  return std::make_unique<detail::RewriterJitty>(specification, used_data_equation_selector(specification));
}

#ifdef MCRL2_ENABLE_JITTYC

/// Sets the MCRL2_COMPILEREWRITER environment variable, from which every
/// compiling rewriter reads the script that compiles its generated code, to
/// \p compile_script unless the user has set it. Must be called before other
/// threads start, because setenv is not thread safe with respect to concurrent
/// getenv calls.
void mcrl2_data_set_compile_rewriter_script(rust::Str compile_script);

/// Creates a compiling rewriter, which generates C++ code for the rewrite rules
/// of \p specification and compiles it with \p compile_script into a shared
/// library that is loaded into this process.
///
/// mCRL2 only reads the script location from the MCRL2_COMPILEREWRITER
/// environment variable, so it is set here when the user has not set it. Note
/// that setenv is not thread safe with respect to concurrent getenv calls.
std::unique_ptr<detail::RewriterCompilingJitty> mcrl2_create_rewriter_jittyc(const data::data_specification& specification,
    rust::Str compile_script);

inline
std::unique_ptr<atermpp::aterm> mcrl2_rewriter_jittyc_rewrite(detail::RewriterCompilingJitty& rewriter,
    const atermpp::detail::_aterm& term)
{
  atermpp::unprotected_aterm_core tmp(&term);
  detail::RewriterCompilingJitty::substitution_type sigma;
  return std::make_unique<atermpp::aterm>(rewriter.rewrite(atermpp::down_cast<data_expression>(tmp), sigma));
}

#endif

inline
std::unique_ptr<atermpp::aterm> mcrl2_rewriter_jitty_rewrite(detail::RewriterJitty& rewriter,
    const atermpp::detail::_aterm& term)
{
  atermpp::unprotected_aterm_core tmp(&term);
  detail::RewriterJitty::substitution_type sigma;
  return std::make_unique<atermpp::aterm>(rewriter.rewrite(atermpp::down_cast<data_expression>(tmp), sigma));
}

std::unique_ptr<atermpp::aterm> mcrl2_data_expression_replace_variables(const atermpp::detail::_aterm& term,
    const rust::Vec<assignment_pair>& sigma);

inline
bool mcrl2_data_expression_is_variable(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_variable(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_application(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_application(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_abstraction(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_abstraction(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_binder_exists(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_exists_binder(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_binder_forall(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_forall_binder(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_binder_lambda(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_lambda_binder(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_binder_set_comp(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_set_comprehension_binder(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_binder_bag_comp(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_bag_comprehension_binder(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_binder_untyped_set_bag_comp(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_untyped_set_or_bag_comprehension_binder(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_function_symbol(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_function_symbol(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_where_clause(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_where_clause(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_machine_number(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_machine_number(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_untyped_identifier(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_untyped_identifier(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
bool mcrl2_data_expression_is_data_expression(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_data_expression(atermpp::down_cast<atermpp::aterm>(tmp));
}

/// Recursively strips the internal rewriter-only `OpId(name, sort, index)` markers from \p input.
inline
std::unique_ptr<atermpp::aterm> mcrl2_data_expression_remove_index(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return std::make_unique<atermpp::aterm>(detail::remove_index(atermpp::down_cast<atermpp::aterm>(tmp)));
}

inline
bool mcrl2_is_data_sort_expression(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::is_sort_expression(atermpp::down_cast<atermpp::aterm>(tmp));
}

inline
rust::String mcrl2_data_expression_to_string(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::pp(atermpp::down_cast<data::data_expression>(tmp));
}

inline
rust::String mcrl2_sort_expression_to_string(const atermpp::detail::_aterm& input)
{
  atermpp::unprotected_aterm_core tmp(&input);
  return data::pp(atermpp::down_cast<data::sort_expression>(tmp));
}

/// Returns \p components as an aterm_list.
///
/// With \p strip_index set, the internal rewriter-only `OpId(name, sort, index)`
/// function symbols are rewritten into the `OpIdNoIndex(name, sort)` form that
/// mCRL2 uses in its serialised (binary aterm) representation, so callers
/// observe exactly the terms that mCRL2 would write to disk. mCRL2 applies that
/// transformation to a whole data specification while writing it; here it is
/// applied per list, and only to the three lists that can contain function
/// symbols. Sorts and aliases consist of sort expressions alone, so stripping
/// would be a traversal without effect there.
template <typename Container>
inline
std::unique_ptr<atermpp::aterm> mcrl2_data_specification_components(const Container& components, bool strip_index)
{
  // These containers are std::vectors, so this selects the linear
  // make_list_backward overload rather than reversing an input range.
  atermpp::aterm_list list(components.begin(), components.end());
  return std::make_unique<atermpp::aterm>(strip_index ? detail::remove_index(list) : atermpp::aterm(list));
}

/// Returns the user-defined sorts of the data specification as an aterm_list.
inline
std::unique_ptr<atermpp::aterm> mcrl2_data_specification_user_defined_sorts(const data_specification& spec)
{
  return mcrl2_data_specification_components(spec.user_defined_sorts(), /* strip_index = */ false);
}

/// Returns the user-defined aliases of the data specification as an aterm_list.
inline
std::unique_ptr<atermpp::aterm> mcrl2_data_specification_user_defined_aliases(const data_specification& spec)
{
  return mcrl2_data_specification_components(spec.user_defined_aliases(), /* strip_index = */ false);
}

/// Returns the user-defined constructors of the data specification as an
/// aterm_list, in the serialised `OpIdNoIndex` form.
inline
std::unique_ptr<atermpp::aterm> mcrl2_data_specification_user_defined_constructors(const data_specification& spec)
{
  return mcrl2_data_specification_components(spec.user_defined_constructors(), /* strip_index = */ true);
}

/// Returns the user-defined mappings of the data specification as an
/// aterm_list, in the serialised `OpIdNoIndex` form.
inline
std::unique_ptr<atermpp::aterm> mcrl2_data_specification_user_defined_mappings(const data_specification& spec)
{
  return mcrl2_data_specification_components(spec.user_defined_mappings(), /* strip_index = */ true);
}

/// Returns the user-defined equations of the data specification as an
/// aterm_list, in the serialised `OpIdNoIndex` form.
inline
std::unique_ptr<atermpp::aterm> mcrl2_data_specification_user_defined_equations(const data_specification& spec)
{
  return mcrl2_data_specification_components(spec.user_defined_equations(), /* strip_index = */ true);
}

/// Parses and type checks a variable declaration list (e.g. `"w: Nat; v: Bool;"`)
/// against \p spec, returning the parsed variables as a variable_list aterm.
///
/// Declared non-inline since parsing/type checking can throw on malformed
/// input; the Rust binding surfaces that as a `Result::Err` rather than an
/// abort (see data.cpp and src/data.rs).
std::unique_ptr<atermpp::aterm> mcrl2_data_parse_variables(rust::Str text, const data_specification& spec);

/// Parses and type checks a data expression (e.g. a partition rule's guard)
/// against \p spec, with \p variables (a variable_list aterm, typically the
/// result of mcrl2_data_parse_variables) in scope, returning the parsed
/// expression as a data_expression aterm.
///
/// Declared non-inline for the same reason as mcrl2_data_parse_variables.
std::unique_ptr<atermpp::aterm> mcrl2_data_parse_data_expression(
    rust::Str text, const atermpp::detail::_aterm& variables, const data_specification& spec);

} // namespace mcrl2::data

#endif // MCRL2_SYS_CPP_DATA_H