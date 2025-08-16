#[derive(Debug)]
pub struct Json {
    object: BTreeMap<String, String>,
}

impl From<Task> for Json {
    fn from(value: Task) -> Self {
        let mut map = BTreeMap::new();

        map.insert("id".to_string(), value.id().to_string());

        map.insert("description".to_string(), value.description().to_string());

        map.insert("status".to_string(), value.status().as_str().to_string());

        map.insert(
            "created_at".to_string(),
            value.created_at_as_unix().to_string(),
        );
        map.insert(
            "updated_at".to_string(),
            value.updated_at_as_unix().to_string(),
        );

        Json { object: map }
    }
}

impl From<BTreeMap<String, String>> for Json {
    fn from(value: BTreeMap<String, String>) -> Self {
        Json { object: value }
    }
}

impl Into<String> for Json {
    fn into(self) -> String {
        let mut buffer: String = String::from("{");

        for (i, (key, value)) in self.get_all().iter().enumerate() {
            if i != 0 {
                buffer.push(',');
            }
            let entry = format!(r#""{}":"{}""#, key, value);
            buffer.push_str(&entry);
        }
        buffer.push('}');

        buffer
    }
}

impl TryFrom<&str> for Json {
    type Error = JsonParseError;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        let trimmed = input.trim().trim_start_matches('{').trim_end_matches('}');
        let mut map = BTreeMap::new();

        for pair in split_outside_quotes(trimmed, ',') {
            let mut parts = pair.splitn(2, ':');
            let key = parts
                .next()
                .ok_or(JsonParseError::InvalidInput(input.to_string()))?
                .trim()
                .trim_matches('"');
            let value = parts
                .next()
                .ok_or(JsonParseError::InvalidInput(input.to_string()))?
                .trim()
                .trim_matches('"');

            map.insert(key.to_string(), value.to_string());
        }

        Ok(Json::from(map))
    }
}
use crate::error::JsonParseError;
use crate::task::Task;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Display;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};

impl Json {
    pub(crate) fn get(&self, key: &str) -> Option<&String> {
        self.object.get(key)
    }

    pub fn get_all(&self) -> BTreeMap<String, String> {
        self.object.clone()
    }
}
fn split_outside_quotes(s: &str, delimiter: char) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    let mut in_quotes: bool = false;

    for character in s.chars() {
        match character {
            '"' => {
                in_quotes = !in_quotes;
                current.push(character);
            }

            d if d == delimiter && !in_quotes => {
                result.push(current);
                current = String::new();
            }
            _ => {
                current.push(character);
            }
        }
    }
    result.push(current);

    result
}

pub fn write_json_objects_to_file(
    json_objects: &Vec<String>,
    file: File,
) -> Result<(), Box<dyn Error>> {
    {
        let mut writer = BufWriter::new(file);

        writeln!(writer, "{}", "[")?;

        for (i, object) in json_objects.iter().enumerate() {
            if i == json_objects.len() - 1 {
                writeln!(writer, "{}", object)?;
            } else {
                writeln!(writer, "{},", object)?;
            }
        }

        writeln!(writer, "{}", "]")?;
    }

    Ok(())
}
pub fn read_stringified_json_objects_from_file(file: &File) -> Result<Vec<String>, Box<dyn Error>> {
    let mut result = Vec::new();
    {
        let reader = BufReader::new(file);

        for line_result in reader.lines() {
            let line = line_result?;

            if line.trim() == "[" || line.trim() == "]" {
                continue;
            }

            result.push(line.trim_end_matches(",").to_string());
        }
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use crate::json::{split_outside_quotes, Json};
    use crate::task::Task;

    #[test]
    fn task_into_json() {
        let task = Task::default();

        let json = Json::from(task.clone());

        assert_eq!(task, Task::try_from(json).unwrap())
    }
    #[test]
    fn test_split_outside_quotes() {
        let test_string = r#""foo":"bar","yolo":"swag""#;

        let result = split_outside_quotes(test_string, ',');

        let should_result = vec![
            "\"foo\":\"bar\"".to_string(),
            "\"yolo\":\"swag\"".to_string(),
        ];

        assert_eq!(result, should_result)
    }
    #[test]
    fn test_split_outside_quotes_with_delimiter_inside_quotes() {
        let test_string = r#""foo":"bar","yolo":",,,swag""#;

        let result = split_outside_quotes(test_string, ',');

        let should_result = vec![
            "\"foo\":\"bar\"".to_string(),
            "\"yolo\":\",,,swag\"".to_string(),
        ];

        assert_eq!(result, should_result)
    }
    #[test]
    fn test_split_outside_quotes_with_multiple_delimiters_outside_quotes() {
        let test_string = r#""foo":"bar",,"yolo":"swag""#;

        let result = split_outside_quotes(test_string, ',');

        let should_result = vec![
            "\"foo\":\"bar\"".to_string(),
            "".to_string(),
            "\"yolo\":\"swag\"".to_string(),
        ];

        assert_eq!(result, should_result)
    }
    #[test]
    fn test_split_outside_quotes_empty_string() {
        let test_string = "";

        let result = split_outside_quotes(test_string, ',');

        let should_result: Vec<String> = vec!["".to_string()];

        assert_eq!(result, should_result);
    }
    #[test]
    fn test_split_outside_quotes_no_quotes() {
        let test_string = r#"foo,bar,baz"#;

        let result = split_outside_quotes(test_string, ',');

        let should_result = vec!["foo".to_string(), "bar".to_string(), "baz".to_string()];

        assert_eq!(result, should_result);
    }
    #[test]
    fn test_split_outside_quotes_leading_trailing_commas() {
        let test_string = r#", "foo":"bar", "#;

        let result = split_outside_quotes(test_string, ',');

        let should_result = vec![
            "".to_string(),
            " \"foo\":\"bar\"".to_string(),
            " ".to_string(),
        ];

        assert_eq!(result, should_result);
    }
    #[test]
    fn test_split_outside_quotes_escaped_quotes_inside() {
        let test_string = "\"foo:\\\"bar\\\"\",\"baz\"";

        let result = split_outside_quotes(test_string, ',');

        let should_result = vec!["\"foo:\\\"bar\\\"\"".to_string(), "\"baz\"".to_string()];

        assert_eq!(result, should_result);
    }
}
