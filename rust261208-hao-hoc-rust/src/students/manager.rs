use super::model::{AcademicRank, Gender, Student, StudentDetails};

#[derive(Debug, Default)]
pub struct Manager {
    students: Vec<Student>,
    last_id: u64,
}

impl Manager {
    pub fn add(&mut self, details: StudentDetails) -> Option<u64> {
        let id = self.last_id.checked_add(1)?;
        self.students.push(Student { id, details });
        self.last_id = id;
        Some(id)
    }

    pub fn students(&self) -> &[Student] {
        &self.students
    }

    pub fn find_by_id(&self, id: u64) -> Option<&Student> {
        self.index_of(id).map(|index| &self.students[index])
    }

    pub fn find_by_name(&self, name: &str) -> impl Iterator<Item = &Student> + '_ {
        let needle = name.to_lowercase();
        self.students
            .iter()
            .filter(move |student| student.details.name.to_lowercase().contains(&needle))
    }

    pub fn entry(&mut self, id: u64) -> Option<StudentEntry<'_>> {
        let index = self.index_of(id)?;
        Some(StudentEntry {
            students: &mut self.students,
            index,
        })
    }

    fn index_of(&self, id: u64) -> Option<usize> {
        self.students.iter().position(|student| student.id == id)
    }

    pub fn stats(&self) -> Option<Stats<'_>> {
        let total = self.students.len();
        let first = self.students.first()?;
        let mut stats = Stats {
            total,
            male_count: 0,
            female_count: 0,
            average_score: 0.0,
            highest: first,
            lowest: first,
            rank_counts: [0; AcademicRank::ALL.len()],
        };
        let mut score_total = 0.0;
        for student in &self.students {
            let score = student.details.score.value();
            match student.details.gender {
                Gender::Male => stats.male_count += 1,
                Gender::Female => stats.female_count += 1,
            }
            score_total += score;
            if score > stats.highest.details.score.value() {
                stats.highest = student;
            }
            if score < stats.lowest.details.score.value() {
                stats.lowest = student;
            }
            stats.rank_counts[student.details.score.rank() as usize] += 1;
        }
        stats.average_score = score_total / total as f64;
        Some(stats)
    }
}

pub struct StudentEntry<'a> {
    students: &'a mut Vec<Student>,
    index: usize,
}

impl StudentEntry<'_> {
    pub fn student(&self) -> &Student {
        &self.students[self.index]
    }

    pub fn update(self, details: StudentDetails) {
        self.students[self.index].details = details;
    }

    pub fn remove(self) {
        self.students.remove(self.index);
    }
}

#[derive(Debug)]
pub struct Stats<'a> {
    pub total: usize,
    pub male_count: usize,
    pub female_count: usize,
    pub average_score: f64,
    pub highest: &'a Student,
    pub lowest: &'a Student,
    rank_counts: [usize; AcademicRank::ALL.len()],
}

impl Stats<'_> {
    pub fn rank_count(&self, rank: AcademicRank) -> usize {
        self.rank_counts[rank as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::students::model::Score;

    fn details(name: &str, gender: Gender, score: f64) -> StudentDetails {
        StudentDetails {
            name: name.to_owned(),
            age: 20,
            gender,
            score: Score::new(score).unwrap(),
        }
    }

    #[test]
    fn ids_survive_deletion_and_updates_preserve_identity() {
        let mut manager = Manager::default();
        assert_eq!(manager.add(details("An", Gender::Male, 8.0)), Some(1));
        assert_eq!(manager.add(details("Binh", Gender::Female, 7.0)), Some(2));
        manager.entry(1).unwrap().remove();
        assert!(manager.entry(1).is_none());
        manager
            .entry(2)
            .unwrap()
            .update(details("Updated", Gender::Female, 9.0));
        assert_eq!(manager.find_by_id(2).unwrap().id, 2);
        assert_eq!(manager.find_by_id(2).unwrap().details.name, "Updated");
        assert_eq!(manager.add(details("Chi", Gender::Female, 5.0)), Some(3));
    }

    #[test]
    fn name_search_is_case_insensitive_substring_matching() {
        let mut manager = Manager::default();
        manager.add(details("Nguyễn Ánh", Gender::Female, 8.0));
        manager.add(details("Bình", Gender::Male, 7.0));
        let matches: Vec<_> = manager
            .find_by_name("ÁNH")
            .map(|student| student.id)
            .collect();
        assert_eq!(matches, [1]);
    }

    #[test]
    fn empty_manager_has_no_stats() {
        assert!(Manager::default().stats().is_none());
    }

    #[test]
    fn stats_aggregate_ranks_and_keep_first_on_tied_extrema() {
        let mut manager = Manager::default();
        manager.add(details("First high", Gender::Male, 9.0));
        manager.add(details("Low", Gender::Female, 5.0));
        manager.add(details("Second high", Gender::Female, 9.0));
        let stats = manager.stats().unwrap();
        assert_eq!(stats.total, 3);
        assert_eq!(stats.male_count, 1);
        assert_eq!(stats.female_count, 2);
        assert_eq!(stats.average_score, 23.0 / 3.0);
        assert_eq!(stats.highest.id, 1);
        assert_eq!(stats.lowest.id, 2);
        for (index, rank) in AcademicRank::ALL.into_iter().enumerate() {
            assert_eq!(stats.rank_count(rank), [2, 0, 0, 1, 0][index]);
        }
    }
}
