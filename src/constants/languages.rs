use super::ServiceOption;
 
pub const LANGUAGE_OPTIONS: &[ServiceOption] = &[
    ServiceOption { id: "rust",   label: "Rust",       hint: "alpine + cargo-chef" },
    ServiceOption { id: "node",   label: "Node.js",    hint: "alpine + npm"        },
    ServiceOption { id: "python", label: "Python",     hint: "slim + pip"          },
    ServiceOption { id: "go",     label: "Go",         hint: "alpine + modules"    },
    ServiceOption { id: "java",   label: "Java",       hint: "eclipse-temurin"     },
];
