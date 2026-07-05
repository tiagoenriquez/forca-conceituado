use crate::exceptions::my_exception::MyException;

pub fn string_response(
    result: Result<usize, MyException>,
    message: String,
) -> Result<String, MyException> {
    match result {
        Ok(_) => Ok(message),
        Err(err) => Err(err),
    }
}
