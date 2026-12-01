pub struct DayTenEntry {
    buttons: Vec<Vec<usize>>,
    target: Vec<usize>,
}

pub struct DayTen {
    inputs: Vec<DayTenEntry>,
}

pub const INPUT: &str = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";

impl DayTen {
    pub fn parse(input: &str) -> Self {
        let mut results = Vec::new();
        for line in input.lines() {
            let segs: Vec<&str> = line.split_whitespace().collect();
            let buttons: Vec<Vec<usize>> = segs[1..segs.len() - 1]
                .iter()
                .map(|b| {
                    b.trim_matches(|c| c == '(' || c == ')')
                        .split(',')
                        .filter_map(|s| s.trim().parse().ok())
                        .collect()
                })
                .collect();
            let target: Vec<usize> = segs[segs.len() - 1]
                .trim_matches(|c| c == '{' || c == '}')
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            results.push(DayTenEntry { buttons, target });
        }
        DayTen { inputs: results }
    }

    pub fn calculate(&self) {
        let mut sum = 0;
        for input in self.inputs.iter() {
            let solver = z3::Solver::new();
            let buttons = input
                .buttons
                .iter()
                .map(|btn| {
                    let btn_vars = btn
                        .iter()
                        .map(|&val| z3::ast::Int::new_const(format!("btn_{}_{}", sum, val)))
                        .collect::<Vec<z3::ast::Int>>();
                    btn_vars
                })
                .collect::<Vec<Vec<z3::ast::Int>>>();
            for (i, target_val) in input.target.iter().enumerate() {
                let sum_expr = buttons
                    .iter()
                    .map(|btn_vars| btn_vars[i].clone())
                    .fold(z3::ast::Int::from_i64(0), |acc, x| acc + x)
                    .eq(&z3::ast::Int::from_i64(*target_val as i64));
                solver.assert(&sum_expr);
            }
            if solver.check() == z3::SatResult::Sat {
                let model = solver.get_model().unwrap();
                for btn_vars in buttons.iter() {
                    for var in btn_vars.iter() {
                        let val = model.eval(var, true).unwrap().as_i64().unwrap();
                        print!("{} ", val);
                    }
                    println!();
                }
            } else {
                println!("No solution found");
            }
            sum += 1;
        }
    }
}
