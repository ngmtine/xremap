/// Prints a table to stdout with dynamically calculated widths.
#[allow(dead_code)]
pub fn print_table(table: Vec<Vec<String>>) {
    let mut column_widths: Vec<usize> = table[0].iter().map(|_| 0).collect();
    let column_count = column_widths.len();

    // Find max column widths
    for row in &table {
        for n in 0..column_count {
            column_widths[n] = std::cmp::max(column_widths[n], row[n].chars().count());
        }
    }

    for row in table {
        for n in 0..column_count {
            let padding_size = column_widths[n] - row[n].chars().count();
            let padding = std::iter::repeat(" ").take(padding_size + 1).collect::<String>();
            print!("{}{}", row[n], padding);
        }
        println!("");
    }
}
