use idtm_core::{
    Diagnostic, DiagnosticSeverity, LoopMatchMode, ParsedProgram, parse_program_with_mode,
};

/// Stage 1 of the IDTM Interpreter pipeline: lexes and parses raw UTF-8 Tengwar source
/// and rejects programs with static syntax errors (such as unmatched `ˀ` or `ˁ` loop delimiters).
pub fn parse_and_validate(
    source: &str,
    loop_mode: LoopMatchMode,
) -> Result<ParsedProgram, Vec<Diagnostic>> {
    let parsed = parse_program_with_mode(source, loop_mode);
    let errors: Vec<Diagnostic> = parsed
        .diagnostics
        .iter()
        .filter(|d| d.severity == DiagnosticSeverity::Error)
        .cloned()
        .collect();
    if errors.is_empty() {
        Ok(parsed)
    } else {
        Err(errors)
    }
}
