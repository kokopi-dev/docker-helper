use super::ServiceOption;

pub const STORAGE_OPTIONS: &[ServiceOption] = &[
    ServiceOption { id: "postgres", label: "PostgreSQL", hint: "sql relational"   },
    ServiceOption { id: "mongodb",  label: "MongoDB",    hint: "no-sql documents" },
    ServiceOption { id: "redis",    label: "Redis",      hint: "cache"            },
];
