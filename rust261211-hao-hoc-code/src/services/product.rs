use crate::{
    model::product::{Product, ProductInput},
    repositories::product as product_repository,
};

pub fn get_products() -> Vec<Product> {
    product_repository::find_all()
}

pub fn get_product_by_id(id: u32) -> Option<Product> {
    product_repository::find_by_id(id)
}

pub enum ProductError {
    InvalidInput(Vec<InvalidProductField>),
    NotFound,
    CatalogFull,
}

pub enum InvalidProductField {
    Name,
    Price,
}

fn validate(input: &ProductInput) -> Result<(), ProductError> {
    let mut errors = Vec::new();
    if input.name.trim().is_empty() {
        errors.push(InvalidProductField::Name);
    }
    if !input.price.is_finite() || input.price < 0.0 {
        errors.push(InvalidProductField::Price);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(ProductError::InvalidInput(errors))
    }
}

pub fn create_product(input: ProductInput) -> Result<Product, ProductError> {
    validate(&input)?;
    product_repository::insert(input).ok_or(ProductError::CatalogFull)
}

pub fn update_product(id: u32, input: ProductInput) -> Result<Product, ProductError> {
    validate(&input)?;
    product_repository::update(id, input).ok_or(ProductError::NotFound)
}

pub fn delete_product(id: u32) -> Result<(), ProductError> {
    product_repository::delete(id)
        .then_some(())
        .ok_or(ProductError::NotFound)
}
