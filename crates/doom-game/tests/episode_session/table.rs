//! The rows of a genuine golden, read by the column names of its `#columns` lines.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A row: its columns by name.
pub type Row = BTreeMap<String, String>;

/// `path` under the repository's root.
pub fn root(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

/// The rows of one golden by kind, and by tic where a kind has a `tic` column.
#[derive(Default)]
pub struct Rows {
    by_kind: BTreeMap<String, Vec<Row>>,
    by_tic: BTreeMap<(String, i64), usize>,
}

impl Rows {
    /// Reads a golden's text. A row is as wide as its kind's `#columns` line; a kind without such
    /// a line, and the `Z` totals (name and value pairs), are left out.
    pub fn parse(text: &str) -> Self {
        let mut columns: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut rows = Self::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split(',').collect();
            if f[0] == "#columns" {
                columns.entry(f[1]).or_insert_with(|| f[2..].to_vec());
            }
            let Some(names) = columns.get(f[0]).filter(|_| f[0] != "Z") else {
                continue;
            };
            assert_eq!(names.len() + 1, f.len(), "row width: {line}");
            let owned = |(n, v): (&&str, &&str)| ((*n).to_owned(), (*v).to_owned());
            let row: Row = names.iter().zip(&f[1..]).map(owned).collect();
            let of = rows.by_kind.entry(f[0].to_owned()).or_default();
            if let Some(tic) = row.get("tic").and_then(|t| t.parse().ok()) {
                rows.by_tic.insert((f[0].to_owned(), tic), of.len());
            }
            of.push(row);
        }
        rows
    }

    /// Every row of a kind, in order.
    pub fn of(&self, kind: &str) -> &[Row] {
        self.by_kind.get(kind).map_or(&[], Vec::as_slice)
    }

    /// The rows before `tic`, of the kinds that have a `tic` column.
    pub fn before(&self, tic: i64) -> Self {
        let mut rows = Self::default();
        for (key, at) in self.by_tic.iter().filter(|(k, _)| k.1 < tic) {
            let of = rows.by_kind.entry(key.0.clone()).or_default();
            rows.by_tic.insert(key.clone(), of.len());
            of.push(self.by_kind[&key.0][*at].clone());
        }
        rows
    }

    /// The row of a kind at a tic.
    pub fn at(&self, kind: &str, tic: i64) -> Option<&Row> {
        let at = self.by_tic.get(&(kind.to_owned(), tic))?;
        self.of(kind).get(*at)
    }
}

impl Rows {
    /// The row of a kind at a tic, to change it.
    pub fn at_mut(&mut self, kind: &str, tic: i64) -> Option<&mut Row> {
        let at = *self.by_tic.get(&(kind.to_owned(), tic))?;
        self.by_kind.get_mut(kind)?.get_mut(at)
    }
}

/// A row's column `name` as an integer.
pub fn int(row: &Row, name: &str) -> i64 {
    let text = &row[name];
    text.parse().unwrap_or_else(|_| panic!("{name}: {text}"))
}

/// A row's column `name` as its integers, separated by spaces.
pub fn list(row: &Row, name: &str) -> Vec<i64> {
    let number = |v: &str| v.parse().unwrap_or_else(|_| panic!("{name}: {v}"));
    row[name].split(' ').map(number).collect()
}
