use rust261211_hao_hoc_code::response::{
    ApiError, ApiJson, ApiPath, ApiResponse, ApiResult, ValidationErrors,
};

use crate::{
    model::product::{Product, ProductInput},
    services::product::{self as product_service, InvalidProductField, ProductError},
};

pub async fn get_products() -> ApiResponse<Vec<Product>> {
    ApiResponse::success(product_service::get_products())
        .with_message("Products retrieved successfully")
}

pub async fn get_product_by_id(ApiPath(id): ApiPath<u32>) -> ApiResult<Product> {
    product_service::get_product_by_id(id)
        .map(|product| ApiResponse::success(product).with_message("Product retrieved successfully"))
        .ok_or_else(ApiError::product_not_found)
}

pub async fn create_product(ApiJson(input): ApiJson<ProductInput>) -> ApiResult<Product> {
    let product = product_service::create_product(input)?;
    Ok(ApiResponse::created(product).with_message("Product created successfully"))
}

pub async fn update_product(
    ApiPath(id): ApiPath<u32>,
    ApiJson(input): ApiJson<ProductInput>,
) -> ApiResult<Product> {
    let product = product_service::update_product(id, input)?;
    Ok(ApiResponse::success(product).with_message("Product updated successfully"))
}

pub async fn delete_product(ApiPath(id): ApiPath<u32>) -> ApiResult<()> {
    product_service::delete_product(id)?;
    Ok(ApiResponse::success_without_data().with_message("Product deleted successfully"))
}

impl From<ProductError> for ApiError {
    fn from(error: ProductError) -> Self {
        match error {
            ProductError::InvalidInput(fields) => {
                let mut errors = ValidationErrors::default();
                for field in fields {
                    match field {
                        InvalidProductField::Name => errors.add("name", "Name must not be blank"),
                        InvalidProductField::Price => {
                            errors.add("price", "Price must be a finite, non-negative number");
                        }
                    }
                }
                Self::validation_error(errors)
            }
            ProductError::NotFound => Self::product_not_found(),
            ProductError::CatalogFull => Self::insufficient_storage(),
        }
    }
}
