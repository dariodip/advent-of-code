pub type Solver = fn(&mut crate::input::Input) -> Result<String, String>;

pub struct Year {
    pub year: u16,
    pub solvers: &'static [Solver],
}

pub static YEARS: &[Year] = &[
    Year {
        year: 2021,
        solvers: crate::year2021::SOLVERS,
    },
    Year {
        year: 2026,
        solvers: crate::year2026::SOLVERS,
    },
];

/// Generates the day modules and the `SOLVERS` slice for a single year.
///
/// Days are indexed by position: the first entry solves day 1, the second
/// solves day 2, and so on. A year only needs to list the days it implements.
macro_rules! days {
    ($($day:ident),* $(,)?) => {
        $(mod $day;)*

        pub static SOLVERS: &[crate::years::Solver] = &[
            $({
                fn run(input: &mut crate::input::Input) -> Result<String, String> {
                    $day::solve(input).map(|answer| answer.to_string())
                }
                run
            }),*
        ];
    };
}

pub(crate) use days;
