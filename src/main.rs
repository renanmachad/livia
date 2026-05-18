pub(crate) mod language;
pub(crate) mod lexer;
pub(crate) mod scanner;
pub(crate) mod tokens;

use language::parse_language;
use scanner::Scanner;
use std::env;
use std::fs::{self};

static FILE_EXTENSION: &str = ".li";

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!(
            // TODO: Implement multi-language loggin at the future using provided language target by user
            "Número de argumentos mínimos incorreto tamanho atual {}",
            args.len()
        );
        kill_program();
    }

    let selected_language = &args[2];
    let main_file = &args[1];
    // will be used to parse both language from writed files and for logging
    let _language = match parse_language(selected_language) {
        Ok(lang) => lang,
        Err(msg) => {
            // TODO: Use warning logging just, if not provided correctly use en-US
            eprintln!("{msg}");
            return;
        }
    };

    validate_file_name(main_file);

    let content = fs::read_to_string(main_file).unwrap_or_else(|err| {
        // TODO: Use logging too
        eprintln!("Erro ao ler arquivo: {err}");
        kill_program();
        // content expepct always string but the program will be killed before reach this piece of code.
        return String::from("");
    });

    let scanner = Scanner::new(content);
    let tokens = scanner.scan_tokens();

    dbg!(tokens);

    // TODO: Read the specified file
}

fn validate_file_name(name: &String) {
    if !name.ends_with(FILE_EXTENSION) {
        eprintln!(
            "Arquivo {} com extensão incorreta, verifique se ele termina com `.li`",
            name
        );
        kill_program();
    }
}

fn kill_program() {
    std::process::exit(1);
}
