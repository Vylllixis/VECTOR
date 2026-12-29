//! Statistiques descriptives et historique borné.
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub count: usize,
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    pub median: f64,
    pub std_dev: f64,
    pub p95: f64,
    pub p99: f64,
}

impl Summary {
    /// Quantiles par interpolation linéaire (type 7) ; écart-type de la population.
    /// Les valeurs non finies sont ignorées. None si aucune donnée.
    pub fn of(values: impl IntoIterator<Item = f64>) -> Option<Self> {
        let mut v: Vec<f64> = values.into_iter().filter(|x| x.is_finite()).collect();
        if v.is_empty() {
            return None;
        }
        v.sort_unstable_by(f64::total_cmp);
        let n = v.len() as f64;
        let mean = v.iter().sum::<f64>() / n;
        let var = v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
        let q = |p: f64| {
            let k = p * (v.len() - 1) as f64;
            let i = k.floor() as usize;
            let hi = v[(i + 1).min(v.len() - 1)];
            v[i] + (hi - v[i]) * (k - i as f64)
        };
        Some(Self {
            count: v.len(),
            mean,
            min: v[0],
            max: v[v.len() - 1],
            median: q(0.5),
            std_dev: var.sqrt(),
            p95: q(0.95),
            p99: q(0.99),
        })
    }
}

/// Tampon circulaire à capacité fixe : aucune allocation après création.
#[derive(Clone, Debug)]
pub struct Ring<T> {
    buf: Vec<T>,
    cap: usize,
    /// Nombre total d'insertions depuis la création ou le dernier effacement.
    total: u64,
}

impl<T: Copy> Ring<T> {
    pub fn new(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap.max(1)),
            cap: cap.max(1),
            total: 0,
        }
    }
    pub fn push(&mut self, v: T) {
        if self.buf.len() < self.cap {
            self.buf.push(v);
        } else {
            let i = (self.total % self.cap as u64) as usize;
            self.buf[i] = v;
        }
        self.total += 1;
    }
    pub fn total(&self) -> u64 {
        self.total
    }
    pub fn len(&self) -> usize {
        self.buf.len()
    }
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }
    pub fn clear(&mut self) {
        self.buf.clear();
        self.total = 0;
    }
    /// Éléments d'index absolu ≥ `since` encore présents, du plus ancien au plus récent.
    pub fn since(&self, since: u64) -> impl Iterator<Item = T> + '_ {
        let first = self.total - self.buf.len() as u64;
        (since.clamp(first, self.total)..self.total)
            .map(|i| self.buf[(i % self.cap as u64) as usize])
    }
    pub fn iter(&self) -> impl Iterator<Item = T> + '_ {
        self.since(0)
    }
}
