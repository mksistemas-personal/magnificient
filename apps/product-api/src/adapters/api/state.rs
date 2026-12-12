use crate::application::{
    CreateProductRequest, CreateProductService, CreateSupplierProductRequest,
    CreateSupplierProductService, DeleteOrganizationProductsService, DeleteProductRequest,
    DeleteProductService, FindProductsRequest, FindProductsService, GetProductByIdRequest,
    GetProductByIdService, ProductPersistence, ProductSupplierPersistence, UpdateProductRequest,
    UpdateProductService,
};
use crate::config::ProductAppConfig;
use crate::domain::{Product, ProductRepository, SupplierProduct, SupplierProductRepository};
use crate::infrastructure::{
    InMemorySupplierProductRepository, PostgresProductRepository, PostgresSupplierProductRepository,
};
use database::DatabaseConnection;
use messaging::RabbitMqPublisher;
use shared::entities::{
    AsyncAddEntityUseCase, AsyncDeleteEntityUseCase, AsyncGetAllUseCase, AsyncGetByIdUseCase,
    AsyncUpdateEntityUseCase, BusinessError,
};
use shared::types::Page;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<ProductAppConfig>,
    pub tenant: String,
    pub db: DatabaseConnection,
    pub message_publisher: Option<Arc<RabbitMqPublisher>>,
    pub create_product: Arc<dyn AsyncAddEntityUseCase<CreateProductRequest, Product>>,
    pub create_supplier_product:
        Arc<dyn AsyncAddEntityUseCase<CreateSupplierProductRequest, Vec<SupplierProduct>>>,
    pub update_product: Arc<dyn AsyncUpdateEntityUseCase<UpdateProductRequest, Product>>,
    pub delete_product: Arc<dyn AsyncDeleteEntityUseCase<DeleteProductRequest, ()>>,
    pub delete_organization_products: Arc<DeleteOrganizationProductsService>,
    pub get_product: Arc<dyn AsyncGetByIdUseCase<GetProductByIdRequest, Product>>,
    pub find_products: Arc<dyn AsyncGetAllUseCase<FindProductsRequest, Page<Product>>>,
}

impl AppState {
    pub fn new(config: Arc<ProductAppConfig>, db: DatabaseConnection) -> Self {
        let pool = db.pool().clone();
        let persistence = ProductPersistence::new(PostgresProductRepository::new(), pool.clone())
            .with_unit_of_work(db.unit_of_work());
        let supplier_product_persistence =
            ProductSupplierPersistence::new(PostgresSupplierProductRepository::new(), pool)
                .with_unit_of_work(db.unit_of_work());
        Self::from_persistence(
            config,
            db,
            String::new(),
            None,
            persistence,
            supplier_product_persistence,
        )
    }

    pub fn new_with_publisher(
        config: Arc<ProductAppConfig>,
        db: DatabaseConnection,
        message_publisher: Arc<RabbitMqPublisher>,
    ) -> Self {
        let mut state = Self::new(config, db);
        state.message_publisher = Some(message_publisher);
        state
    }

    pub fn new_with_repository(
        config: Arc<ProductAppConfig>,
        db: DatabaseConnection,
        repository: impl ProductRepository + 'static,
    ) -> Self {
        Self::new_with_repositories(
            config,
            db,
            String::new(),
            repository,
            InMemorySupplierProductRepository::default(),
        )
    }

    pub fn new_with_repositories(
        config: Arc<ProductAppConfig>,
        db: DatabaseConnection,
        tenant: impl Into<String>,
        product_repository: impl ProductRepository + 'static,
        supplier_product_repository: impl SupplierProductRepository + 'static,
    ) -> Self {
        let persistence = ProductPersistence::new_without_pool(product_repository);
        let supplier_product_persistence =
            ProductSupplierPersistence::new_without_pool(supplier_product_repository);
        Self::from_persistence(
            config,
            db,
            tenant.into(),
            None,
            persistence,
            supplier_product_persistence,
        )
    }

    pub fn for_tenant_schema(&self, schema: &str, tenant: &str) -> Result<Self, BusinessError> {
        let product_unit_of_work = self
            .db
            .unit_of_work()
            .with_schema(schema.to_owned())
            .map_err(|error| BusinessError::invalid_data(error.to_string()))?;
        let supplier_product_unit_of_work =
            self.db
                .unit_of_work()
                .with_schema(schema.to_owned())
                .map_err(|error| BusinessError::invalid_data(error.to_string()))?;
        let pool = self.db.pool().clone();
        let persistence = ProductPersistence::new(PostgresProductRepository::new(), pool)
            .with_unit_of_work(product_unit_of_work);
        let supplier_product_persistence = ProductSupplierPersistence::new(
            PostgresSupplierProductRepository::new(),
            self.db.pool().clone(),
        )
        .with_unit_of_work(supplier_product_unit_of_work);
        Ok(Self::from_persistence(
            self.config.clone(),
            self.db.clone(),
            tenant.to_owned(),
            self.message_publisher.clone(),
            persistence,
            supplier_product_persistence,
        ))
    }

    fn from_persistence(
        config: Arc<ProductAppConfig>,
        db: DatabaseConnection,
        tenant: String,
        message_publisher: Option<Arc<RabbitMqPublisher>>,
        persistence: ProductPersistence,
        supplier_product_persistence: ProductSupplierPersistence,
    ) -> Self {
        Self {
            config,
            tenant,
            db,
            message_publisher,
            create_product: Arc::new(CreateProductService::new(persistence.clone())),
            create_supplier_product: Arc::new(CreateSupplierProductService::new(
                persistence.clone(),
                supplier_product_persistence,
            )),
            update_product: Arc::new(UpdateProductService::new(persistence.clone())),
            delete_product: Arc::new(DeleteProductService::new(persistence.clone())),
            delete_organization_products: Arc::new(DeleteOrganizationProductsService::new(
                persistence.clone(),
            )),
            get_product: Arc::new(GetProductByIdService::new(persistence.clone())),
            find_products: Arc::new(FindProductsService::new(persistence)),
        }
    }
}
