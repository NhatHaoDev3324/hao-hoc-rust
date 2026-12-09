use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
}

impl fmt::Display for Gender {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Male => "Male",
            Self::Female => "Female",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AcademicRank {
    Excellent,
    Good,
    Fair,
    Average,
    Weak,
}

impl AcademicRank {
    pub const ALL: [Self; 5] = [
        Self::Excellent,
        Self::Good,
        Self::Fair,
        Self::Average,
        Self::Weak,
    ];
}

impl fmt::Display for AcademicRank {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Excellent => "Xuất sắc",
            Self::Good => "Giỏi",
            Self::Fair => "Khá",
            Self::Average => "Trung bình",
            Self::Weak => "Yếu",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Score(f64);

impl Score {
    pub fn new(value: f64) -> Option<Self> {
        (0.0..=10.0).contains(&value).then_some(Self(value))
    }

    pub fn value(self) -> f64 {
        self.0
    }

    pub fn rank(self) -> AcademicRank {
        match self.0 {
            score if score >= 9.0 => AcademicRank::Excellent,
            score if score >= 8.0 => AcademicRank::Good,
            score if score >= 6.5 => AcademicRank::Fair,
            score if score >= 5.0 => AcademicRank::Average,
            _ => AcademicRank::Weak,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StudentDetails {
    pub name: String,
    pub age: u8,
    pub gender: Gender,
    pub score: Score,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Student {
    pub id: u64,
    pub details: StudentDetails,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_rejects_values_outside_supported_range_and_non_finite_values() {
        for value in [-0.01, 10.01, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(Score::new(value), None);
        }
        assert_eq!(Score::new(0.0).unwrap().value(), 0.0);
        assert_eq!(Score::new(10.0).unwrap().value(), 10.0);
    }

    #[test]
    fn score_rank_boundaries_are_inclusive_at_each_minimum() {
        let boundaries = [
            (0.0, AcademicRank::Weak),
            (4.99, AcademicRank::Weak),
            (5.0, AcademicRank::Average),
            (6.49, AcademicRank::Average),
            (6.5, AcademicRank::Fair),
            (7.99, AcademicRank::Fair),
            (8.0, AcademicRank::Good),
            (8.99, AcademicRank::Good),
            (9.0, AcademicRank::Excellent),
            (10.0, AcademicRank::Excellent),
        ];
        for (value, expected) in boundaries {
            assert_eq!(Score::new(value).unwrap().rank(), expected);
        }
    }
}
