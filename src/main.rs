use std::{collections::HashSet, error::Error, path::Path};

use oxc_allocator::Allocator;
use oxc_ast::ast::SourceType;
use oxc_ast_visit::Visit;
use oxc_parser::Parser;
use oxc_semantic::ScopeFlags;
use walkdir::WalkDir;

fn check_for_file(file: &Path, allocator: &Allocator) -> Result<(), Box<dyn Error>> {
    let source_text = std::fs::read_to_string(file)?;
    let source_type = SourceType::from_path(file)?;
    let ret = Parser::new(allocator, &source_text, source_type).parse();

    for error in ret.errors {
        let error = error.with_source_code(source_text.clone());
        println!("{error:?}");
    }

    let program = ret.program;
    let mut ast_pass = EnforceTsDoc::default();
    ast_pass.visit_program(&program);

    for f in ast_pass.remove {
        ast_pass.functions.remove(&f);
    }

    let comments = &program.comments;
    for comment in comments {
        ast_pass.functions.remove(&comment.attached_to);
    }

    if !ast_pass.functions.is_empty() {
        return Err(format!("Function without comment found in {}", file.display()).into());
    }
    Ok(())
}

fn is_hidden(entry: &walkdir::DirEntry) -> bool {
    if entry.depth() == 0 {
        return false;
    }
    entry
        .file_name()
        .to_str()
        .map_or(false, |e| e.starts_with("."))
}

fn main() -> Result<(), Box<dyn Error>> {
    let allocator = Allocator::default();

    for entry in WalkDir::new("./")
        .into_iter()
        .filter_entry(|e| !is_hidden(e))
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() && path.extension().map_or(false, |ext| ext == "ts") {
            check_for_file(path, &allocator)?;
        }
    }

    Ok(())
}

#[derive(Debug, Default)]
struct EnforceTsDoc {
    functions: HashSet<u32>,
    remove: HashSet<u32>,
}

impl<'a> Visit<'a> for EnforceTsDoc {
    fn visit_export_named_declaration(&mut self, it: &oxc_ast::ast::ExportNamedDeclaration<'a>) {
        if let Some(oxc_ast::ast::Declaration::FunctionDeclaration(func)) = &it.declaration {
            self.remove.insert(func.span.start);
            self.functions.insert(it.span.start);
        }
    }
    fn visit_function(&mut self, it: &oxc_ast::ast::Function<'a>, flags: ScopeFlags) {
        if flags.is_function() {
            self.functions.insert(it.span.start);
        }
    }
}
