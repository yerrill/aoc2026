// Floating point values equal accepting small floating point error
fn approx_eq(v_1: f64, v_2: f64) -> bool {
    (v_1 - v_2).abs() < 1e-12
}

pub struct ConstraintSolver {
    keys: Vec<String>,
    lhs: Vec<Vec<f64>>,
    rhs: Vec<f64>,
    width: usize,
}

impl ConstraintSolver {
    pub fn new() -> Self {
        Self {
            keys: Vec::new(),
            lhs: Vec::new(),
            rhs: Vec::new(),
            width: 0,
        }
    }
    pub fn add_constraint(&mut self, lhs: Vec<(String, f64)>, rhs: f64) {
        let mut row: Vec<f64> = vec![0.0; self.width];

        for (key, value) in lhs {
            let existing_key = self.keys.iter().position(|k| k == &key);

            if let Some(index) = existing_key {
                row[index] += value;
            } else {
                self.keys.push(key);
                self.lhs.iter_mut().for_each(|r| r.push(0.0));
                self.width += 1;
                row.push(value);
            }
        }

        self.lhs.push(row);
        self.rhs.push(rhs);
    }

    fn swap(&mut self, row_1: usize, row_2: usize) {
        self.lhs.swap(row_1, row_2);
        self.rhs.swap(row_1, row_2);
    }

    /// Modify the contents of one row (`change`) using the contents of another (`using`) via `apply`.
    fn apply_row_using(&mut self, change: usize, using: usize, apply: impl Fn(f64, f64) -> f64) {
        assert_ne!(change, using, "target and source rows must differ");

        let (change_row, using_row) = if change < using {
            let (head, tail) = self.lhs.split_at_mut(using);
            (&mut head[change], &tail[0])
        } else {
            let (head, tail) = self.lhs.split_at_mut(change);
            (&mut tail[0], &head[using])
        };

        for (t, s) in change_row.iter_mut().zip(using_row) {
            *t = apply(*t, *s);
        }
    }

    fn eliminate_row(&mut self, elim: usize, using: usize, col: usize) {
        let c = -self.lhs[elim][col] / self.lhs[using][col];
        self.apply_row_using(elim, using, |e, u| e + c * u);
        self.rhs[elim] += c * self.rhs[using];
        self.lhs[elim][col] = 0.0; // kill floating-point residue
    }

    fn normalize_row(&mut self, row: usize, col: usize) {
        let c: f64 = self.lhs[row][col];

        for t in self.lhs[row].iter_mut() {
            *t /= c;
        }

        self.rhs[row] /= c;
    }
    fn zero(&self, row: usize, col: usize) -> bool {
        approx_eq(self.lhs[row][col], 0.0)
    }

    fn isolate_variable(&mut self, row: usize, col: usize) {
        let mut count = 0;

        while count < self.lhs.len() {
            if count != row && !self.zero(count, col) {
                self.eliminate_row(count, row, col);
            }

            count += 1
        }
    }

    /// Pick the row with the largest magnitude in this column (partial pivoting).
    fn largest_magnitude_column(&self, starting_row: usize, col: usize) -> Option<usize> {
        (starting_row..self.lhs.len())
            .filter(|&r| !self.zero(r, col))
            .max_by(|&a, &b| self.lhs[a][col].abs().total_cmp(&self.lhs[b][col].abs()))
    }

    /// Convert matrix into RREF
    pub fn reduce(&mut self) {
        let mut pivot_row = 0;

        for col in 0..self.width {
            if pivot_row >= self.lhs.len() {
                break;
            }

            let Some(found) = self.largest_magnitude_column(pivot_row, col) else {
                continue; // free variable: no pivot in this column
            };

            self.swap(pivot_row, found);
            self.normalize_row(pivot_row, col);
            self.isolate_variable(pivot_row, col);
            pivot_row += 1;
        }
    }

    fn row_is_resolved(&self, row: usize, col: usize) -> bool {
        approx_eq(self.lhs[row][col], 1.0) && (0..self.width).all(|i| i == col || self.zero(row, i))
    }

    fn get_resolved_row(&self, col: usize) -> Option<usize> {
        (0..self.lhs.len()).find(|&i| self.row_is_resolved(i, col))
    }

    /// Find the value for a solved key.
    pub fn get(&self, key: &str) -> Option<f64> {
        let col = self.keys.iter().position(|k| k == key)?;
        let row = self.get_resolved_row(col)?;
        Some(self.rhs[row])
    }
}

impl std::fmt::Debug for ConstraintSolver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.lhs.is_empty() {
            return write!(f, "ConstraintSolver (no constraints)");
        }

        // Honour `{:.2?}` style precision; otherwise use the default f64 display.
        let precision = f.precision();
        let num = |v: f64| match precision {
            Some(p) => format!("{:.*}", p, v),
            None => format!("{}", v),
        };

        let cells: Vec<Vec<String>> = self
            .lhs
            .iter()
            .map(|row| row.iter().map(|&v| num(v)).collect())
            .collect();
        let rhs: Vec<String> = self.rhs.iter().map(|&v| num(v)).collect();

        // Column widths: widest of the header and every cell in that column.
        let widths: Vec<usize> = self
            .keys
            .iter()
            .enumerate()
            .map(|(j, key)| {
                cells
                    .iter()
                    .map(|r| r[j].chars().count())
                    .chain([key.chars().count()])
                    .max()
                    .unwrap()
            })
            .collect();
        let rhs_w = rhs
            .iter()
            .map(|s| s.chars().count())
            .chain(["rhs".len()])
            .max()
            .unwrap();

        // Header
        for (key, w) in self.keys.iter().zip(&widths) {
            write!(f, "{:>w$} ", key, w = *w)?;
        }
        writeln!(f, "| {:>w$}", "rhs", w = rhs_w)?;

        // Separator
        let total: usize = widths.iter().map(|w| w + 1).sum();
        writeln!(f, "{}+{}", "-".repeat(total), "-".repeat(rhs_w + 1))?;

        // Rows
        for (row, r) in cells.iter().zip(&rhs) {
            for (cell, w) in row.iter().zip(&widths) {
                write!(f, "{:>w$} ", cell, w = *w)?;
            }
            writeln!(f, "| {:>w$}", r, w = rhs_w)?;
        }

        Ok(())
    }
}
