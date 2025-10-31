pub mod status;
pub mod versioned;

pub mod tenancy {
    pub mod tenant;
}

pub mod prelude {
    pub use crate::status::*;
    pub use crate::versioned::*;
    pub use crate::tenancy::tenant::*;
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
