use std::{collections::HashSet, error::Error, path::Path};

use oxc_allocator::Allocator;
use oxc_ast::ast::SourceType;
use oxc_ast_visit::Visit;
use oxc_parser::Parser;
use oxc_semantic::ScopeFlags;

fn main() -> Result<(), Box<dyn Error>> {
    let path = Path::new("test.ts");
    let source_text = std::fs::read_to_string(path)?;
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path)?;
    let ret = Parser::new(&allocator, &source_text, source_type).parse();

    for error in ret.errors {
        let error = error.with_source_code(source_text.clone());
        println!("{error:?}");
    }

    let program = ret.program;
    let mut ast_pass = EnforceTsDoc::default();
    ast_pass.visit_program(&program);

    let comments = &program.comments;
    for comment in comments {
        ast_pass.functions.remove(&comment.attached_to);
    }

    if !ast_pass.functions.is_empty() {
        return Err("Found function without comments".into());
    }

    Ok(())
}

#[derive(Debug, Default)]
struct EnforceTsDoc {
    functions: HashSet<u32>,
}

impl<'a> Visit<'a> for EnforceTsDoc {
    fn visit_function(&mut self, it: &oxc_ast::ast::Function<'a>, flags: ScopeFlags) {
        if flags.is_function() {
            self.functions.insert(it.span.start);
        }
    }
}
