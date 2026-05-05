use std::io::{self, Write};

pub mod compiler {
    pub fn code_compile(code: &str) -> Vec<[&str; 4]> {
        //a fn that takes a regular multiline text and convert it to a multiline string demacated by the new line character
        //e.g"wrt R1 17\nl mov R0 R1\nl add R2 R0 R1\nl wrt M0 5\nl mov R3 M0\nl add R2 R2 R3\nl jmp 4\nl halt"
        fn structure_code(code: &str) -> String {
            let mut structured_code = String::new();
            let lines: Vec<&str> = code.lines().collect();
                for line in lines {
                    structured_code.push_str(line);
                    structured_code.push_str("\n");
                }
                return structured_code;
            }
            let mut code_array_array: Vec<[&str; 4]> = Vec::new();
            for line in code.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                let mut code_array: [&str; 4] = ["", "", "", ""];
                for (j, part) in parts.iter().enumerate() {
                    if j < 4 {
                        code_array[j] = part;
                    }
                }
                code_array_array.push(code_array);
            }

            return code_array_array;
        }
    }
   

   