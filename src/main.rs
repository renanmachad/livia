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
    if args.len() < 2 {
        eprintln!(
            "Número de argumentos mínimos incorreto tamanho atual {}",
            args.len()
        );
        kill_program();
    }

    let selected_language = &args[2];
    let main_file = &args[1];
    let language = match parse_language(selected_language) {
        Ok(lang) => lang,
        Err(msg) => {
            eprintln!("{msg}");
            return;
        }
    };

    validate_file_name(main_file);

    let content = fs::read_to_string(main_file).unwrap_or_else(|err| {
        eprintln!("Erro ao ler arquivo: {err}");
        kill_program();
        // content expepct always string but the program will be killed before reach this piece of code.
        return String::from("");
    });

    let scanner = Scanner::new(content);

    dbg!(main_file);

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
