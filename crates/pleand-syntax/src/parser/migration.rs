use super::Parser;
use crate::fault::{Expected, Fault, Problem};
use crate::migration::{KindOfAnOperation, WrittenChange, WrittenContent, WrittenOperation};
use crate::snapshot::WrittenValue;
use crate::token::{Kind, Sign};
use crate::tree::Span;

const FIRST_WORD: &str = "migration";
const SECOND_LINE: &str = "after";
const NO_MIGRATION: &str = "nothing";
const NOT_MANAGED: &str = "unmanaged";

impl Parser {
    pub(crate) fn first_line_of_a_migration(&mut self) -> Result<Span, Fault> {
        let expected = Expected::FirstLineOfAMigration;
        self.word(FIRST_WORD, expected)?;
        self.name_of_a_migration(expected)
    }

    pub(crate) fn second_line_of_a_migration(&mut self) -> Result<Span, Fault> {
        let expected = Expected::SecondLineOfAMigration;
        self.word(SECOND_LINE, expected)?;
        if self.is_the_word(NO_MIGRATION) {
            return Ok(self.advance());
        }
        self.name_of_a_migration(expected)
    }

    pub(crate) fn written_operations(&mut self) -> Result<Vec<WrittenOperation>, Fault> {
        let mut operations = Vec::new();
        while !self.is(&Kind::End) {
            operations.push(self.written_operation()?);
        }
        Ok(operations)
    }

    fn written_operation(&mut self) -> Result<WrittenOperation, Fault> {
        let word = self.any_name(Expected::Operation)?;
        let kind = match word.text.as_str() {
            "rename" => self.written_rename()?,
            "create" => KindOfAnOperation::Create(self.written_content()?),
            "update" => self.written_update()?,
            "delete" => KindOfAnOperation::Delete(self.written_content()?),
            _ => {
                let problem = Problem::Expected(Expected::Operation);
                return Err(Fault::at(problem, word.span));
            }
        };
        Ok(WrittenOperation {
            word: word.span,
            kind,
        })
    }

    fn written_rename(&mut self) -> Result<KindOfAnOperation, Fault> {
        let from = self.next_address()?;
        self.expect(Sign::FatArrow, Expected::Sign(Sign::FatArrow))?;
        let to = self.next_address()?;
        Ok(KindOfAnOperation::Rename { from, to })
    }

    fn written_content(&mut self) -> Result<WrittenContent, Fault> {
        Ok(WrittenContent {
            address: self.next_address()?,
            ty: self.upper_name(Expected::Type)?,
            fields: self.written_fields()?,
        })
    }

    fn written_update(&mut self) -> Result<KindOfAnOperation, Fault> {
        let address = self.next_address()?;
        self.expect(Sign::OpenBrace, Expected::Sign(Sign::OpenBrace))?;
        let changes = self.entries(Sign::CloseBrace, Self::written_change)?;
        Ok(KindOfAnOperation::Update { address, changes })
    }

    fn written_change(&mut self) -> Result<WrittenChange, Fault> {
        let field = self.name_of_a_written_field()?;
        let before = self.side_of_a_change()?;
        self.expect(Sign::FatArrow, Expected::Sign(Sign::FatArrow))?;
        let start_of_the_other_side = self.start();
        let after = self.side_of_a_change()?;
        if before.is_none() && after.is_none() {
            return Err(Fault::at(
                Problem::Expected(Expected::PlainValue),
                self.span_from(start_of_the_other_side),
            ));
        }
        Ok(WrittenChange {
            field,
            before,
            after,
        })
    }

    fn side_of_a_change(&mut self) -> Result<Option<WrittenValue>, Fault> {
        if !self.is_the_word(NOT_MANAGED) {
            return self.written_value().map(Some);
        }
        let target = self.lower_name(Expected::PlainValue)?;
        if self.is_sign(Sign::Point) {
            let address = self.written_address(target)?;
            return Ok(Some(WrittenValue::Reference(address)));
        }
        Ok(None)
    }
}
