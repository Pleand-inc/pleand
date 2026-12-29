use pleand_migrations::{Migration, NewFile, Questions, RefusedRename};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingAnswers {
    pub needs_a_name: bool,
    pub questions: Questions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMigration {
    pub migration: Migration,
    pub files: [NewFile; 3],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextMigration {
    Refused(Vec<RefusedRename>),
    NothingDiffers,
    AnswersMissing(MissingAnswers),
    Written(NewMigration),
}
