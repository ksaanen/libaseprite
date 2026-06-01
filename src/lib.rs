mod data_model;
mod parser;
mod error_types;
mod file_structure;

use data_model::*;
use parser::*;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn parse_me() {
    let bla: AsepriteFile;
    let parse = parse();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
