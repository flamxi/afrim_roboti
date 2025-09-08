use std::io::{self, Write};

fn main() {
    // ANSI colors (same as your bash script)
    const C_HEAD: &str = "\x1b[38;5;250m"; // light gray
    const C_EYE: &str = "\x1b[38;5;196m"; // red accents
    const C_MOUTH: &str = "\x1b[38;5;240m"; // dark gray
    const RESET: &str = "\x1b[0m";

    // The ASCII art (exactly as in your script)
    let art = r#"                                                  
                     ▓▓▓▓▓▓▓▓                     
                     ▓▓▓▓▓▓▓▓                     
                    ▓▓▓▓▓▓▓▓▓▓                    
            ░░░░░░░░░░░░░░░░░░░░░░░░░░            
         ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░         
        ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░        
        ░░░░░░░░▒▒▒▒░░░░░░░░░░▒▒▒▒░░░░░░░░        
        ░░░░░░▒▒▒▒▒▒▒▒░░░░░░▒▒▒▒▒▒▒▒░░░░░░        
      ▓▓░░░░░▒▒▒▒▒▒▒▒▒▒░░░░▒▒▒▒▒▒▒▒▒▒░░░░░▓▓      
    ▓▓▓▓░░░░▒▒▒▒▒▒▒▒▒▒▒░░░░▒▒▒▒▒▒▒▒▒▒▒░░░░▓▓▓▓    
    ▓▓▓▓░░░░░▒▒▒▒▒▒▒▒▒▒░░░░▒▒▒▒▒▒▒▒▒▒░░░░░▓▓▓▓    
    ▓▓▓▓░░░░░░▒▒▒▒▒▒▒▒░░░░░░▒▒▒▒▒▒▒▒░░░░░░▓▓▓▓    
     ▓▓▓░░░░░░░░▒▒▒▒░░░░░░░░░░▒▒▒▒░░░░░░░░▓▓▓     
        ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░        
        ░░░░░░░▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓░░░░░░░        
        ░░░░░░▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓░░░░░░        
        ░░░░░░▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓░░░░░░        
        ░░░░░░▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓░░░░░░        
        ░░░░░░▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓░░░░░░        
        ░░░░░░▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓░░░░░░        
        ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░        
        ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░        
        ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░        
         ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░         
             ░░░░░░░░░░░░░░░░░░░░░░░░             
                                                  "#;

    // Map each character to its colored version, like the sed pipeline did
    let mut out = String::with_capacity(art.len() * 10); // headroom for ANSI codes
    for ch in art.chars() {
        match ch {
            '▓' => {
                out.push_str(C_MOUTH);
                out.push('▓');
                out.push_str(RESET);
            }
            '▒' => {
                out.push_str(C_EYE);
                out.push('▒');
                out.push_str(RESET);
            }
            '░' => {
                out.push_str(C_HEAD);
                out.push('░');
                out.push_str(RESET);
            }
            _ => out.push(ch),
        }
    }

    // Write to stdout in one go
    let _ = io::stdout().write_all(out.as_bytes());
}
