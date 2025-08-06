use std::env;
use std::fs;

//runs as cargo run <file_path>
//<file_path> is currently custom_doubles.txt
fn main() {
    //collects arguments from command to run, this is where the file path is passed
    let args: Vec<String> = env::args().collect();

    //file path is stored as a string
    let file_path = &args[1];
    
    //prints the file name
    println!("In file {file_path}");
    
    //reads the file and stores the contents in a string
    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");
    
    //assigns the contents of the file to a vector of MyData structs named data
    let data = readfile(&contents);
    
    //checks if the data is valid against the defined ranges
    let ranges = assign_ranges();
    let valid = validate(data.iter().collect(), &ranges);
    
    //if it isn't valid, it prints an error message
    //if it is valid, it prints the data
    if !valid {
        println!("Data validation failed.");
        return;
    }
    else {
        printvec(&data);
    }

}
    
    // Reads the file and parses it into a vector of MyData structs
    fn readfile(contents: &str) -> Vec<MyData> {
        //creates the (eventual) return vector
        let mut data = Vec::new();

        //for each line in the contents, it splits the line by whitespace,
        //parses the numbers, and collects them into a vector of f64
        for line in contents.lines() {
            let nums: Vec<f64> = line.split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            //if the vector has exactly 8 numbers, it creates a MyData struct
            //and pushes it to the data vector
            if nums.len() == 8 {
                data.push(MyData {
                    field1: nums[0],
                    field2: nums[1],
                    field3: nums[2],
                    field4: nums[3],
                    field5: nums[4],
                    field6: nums[5],
                    field7: nums[6],
                    field8: nums[7],
                });
            }
        }
        //returns the vector of MyData structs
        data
    }

    // Validates the data against the defined ranges from assign_ranges
    fn validate(data: Vec<&MyData>, ranges: &[Range]) -> bool {
        for row in data {
            if !validate_range(row.field1, &ranges[0]) ||
               !validate_range(row.field2, &ranges[1]) ||
               !validate_range(row.field3, &ranges[2]) ||
               !validate_range(row.field4, &ranges[3]) ||
               !validate_range(row.field5, &ranges[4]) ||
               !validate_range(row.field6, &ranges[5]) ||
               !validate_range(row.field7, &ranges[6]) ||
               !validate_range(row.field8, &ranges[7]) {
                return false;
            }
        }
        true
    }

    // Validates a single value against a range using comparison
    fn validate_range(value: f64, range: &Range) -> bool {
        value >= range.start && value <= range.end
    }

    // Assigns ranges for each field in MyData
    //currently hardcoded based on approximate range of info given,
    //but i'd like to take this input from the user or a config file
    fn assign_ranges() -> Vec<Range> {
        vec![
            Range { start: 0.0, end: 20.0 },
            Range { start: 10.0, end: 100.0 },
            Range { start: 10.0, end: 100.0 },
            Range { start: 5000.0, end: 40000.0 },
            Range { start: 0.0, end: 10.0 },
            Range { start: 0.0, end: 10.0 },
            Range { start: 0.0, end: 10.0 },
            Range { start: 0.0, end: 10.0 },
        ]
    }

    // Prints the data in a formatted way
    // used a function to keep the main function clean
    fn printvec(data: &Vec<MyData>) {
        for (_i,row) in data.iter().enumerate(){
        println!("{} {} {} {} {} {} {} {}", 
                 row.field1, 
                 row.field2, 
                 row.field3, 
                 row.field4, 
                 row.field5, 
                 row.field6, 
                 row.field7, 
                 row.field8);
    }
    }

struct MyData {
    field1: f64,
    field2: f64,
    field3: f64,
    field4: f64,
    field5: f64,
    field6: f64,
    field7: f64,
    field8: f64,
}

struct Range {
    start: f64,
    end: f64,
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_readfile() {
        let contents = "1.0 2.0 3.0 4.0 5.0 6.0 7.0 8.0\n9.0 10.0 11.0 12.0 13.0 14.0 15.0 16.0";
        let data = readfile(contents);
        assert_eq!(data.len(), 2);
        assert_eq!(data[0].field1, 1.0);
        assert_eq!(data[1].field8, 16.0);
    }

    #[test]
    fn test_validate() {
        let data = vec![
            MyData { field1: 5.0, field2: 20.0, field3: 30.0, field4: 10000.0, field5: 5.0, field6: 5.0, field7: 5.0, field8: 5.0 },
            MyData { field1: 15.0, field2: 50.0, field3: 70.0, field4: 20000.0, field5: 2.0, field6: 2.0, field7: 2.0, field8: 2.0 },
        ];
        let ranges = assign_ranges();
        let valid = validate(data.iter().collect(), &ranges);
        assert!(valid);
    }

    #[test]
    fn test_validate_range() {
        let range = Range { start: 0.0, end: 10.0 };
        assert!(validate_range(5.0, &range));
        assert!(!validate_range(15.0, &range));
    }

    //will be adjusted to take user input
    #[test]
    fn test_assign_ranges() {
        let ranges = assign_ranges();
        assert_eq!(ranges.len(), 8);
        assert_eq!(ranges[0].start, 0.0);
        assert_eq!(ranges[0].end, 20.0);
        assert_eq!(ranges[1].start, 10.0);
        assert_eq!(ranges[1].end, 100.0);
        assert_eq!(ranges[2].start, 10.0);
        assert_eq!(ranges[2].end, 100.0);
        assert_eq!(ranges[3].start, 5000.0);
        assert_eq!(ranges[3].end, 40000.0);
        assert_eq!(ranges[4].start, 0.0);
        assert_eq!(ranges[4].end, 10.0);
        assert_eq!(ranges[5].start, 0.0);
        assert_eq!(ranges[5].end, 10.0);
        assert_eq!(ranges[6].start, 0.0);
        assert_eq!(ranges[6].end, 10.0);
        assert_eq!(ranges[7].start, 0.0);
        assert_eq!(ranges[7].end, 10.0);   
    }

}