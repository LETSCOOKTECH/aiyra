use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ServiceScope {
    Singleton,
    Workspace(String),
    Execution(String),
    Transient,
}

#[derive(Debug)]
pub enum ContainerError {
    ServiceNotFound(String),
    ServiceAlreadyRegistered(String),
    ScopeMismatch(String),
}

type ServiceMap = HashMap<TypeId, Arc<dyn Any + Send + Sync>>;

pub struct ServiceContainer {
    scopes: RwLock<HashMap<ServiceScope, ServiceMap>>,
    service_names: RwLock<HashMap<TypeId, String>>,
}

impl ServiceContainer {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            scopes: RwLock::new(HashMap::new()),
            service_names: RwLock::new(HashMap::new()),
        })
    }

    pub async fn register<T: Send + Sync + 'static>(
        &self,
        scope: ServiceScope,
        name: &str,
        instance: Arc<T>,
    ) -> Result<(), ContainerError> {
        let type_id = TypeId::of::<T>();
        let mut scopes = self.scopes.write().await;
        let map = scopes.entry(scope.clone()).or_insert_with(HashMap::new);

        if map.contains_key(&type_id) {
            return Err(ContainerError::ServiceAlreadyRegistered(name.to_string()));
        }

        map.insert(type_id, instance as Arc<dyn Any + Send + Sync>);
        self.service_names
            .write()
            .await
            .insert(type_id, name.to_string());
        Ok(())
    }

    pub async fn resolve<T: Send + Sync + 'static>(
        &self,
        scope: ServiceScope,
    ) -> Result<Arc<T>, ContainerError> {
        let type_id = TypeId::of::<T>();
        let scopes = self.scopes.read().await;

        // Try requested scope first
        if let Some(map) = scopes.get(&scope) {
            if let Some(service) = map.get(&type_id) {
                if let Ok(typed_service) = service.clone().downcast::<T>() {
                    return Ok(typed_service);
                }
            }
        }

        // Fallback to Singleton
        if scope != ServiceScope::Singleton {
            if let Some(map) = scopes.get(&ServiceScope::Singleton) {
                if let Some(service) = map.get(&type_id) {
                    if let Ok(typed_service) = service.clone().downcast::<T>() {
                        return Ok(typed_service);
                    }
                }
            }
        }

        let names = self.service_names.read().await;
        let name = names
            .get(&type_id)
            .cloned()
            .unwrap_or_else(|| "UnknownType".to_string());
        Err(ContainerError::ServiceNotFound(format!(
            "{} in scope {:?}",
            name, scope
        )))
    }

    pub fn create_scope_guard(self: Arc<Self>, scope: ServiceScope) -> ScopeGuard {
        ScopeGuard {
            container: self,
            scope,
        }
    }
}

pub struct ScopeGuard {
    container: Arc<ServiceContainer>,
    scope: ServiceScope,
}

impl Drop for ScopeGuard {
    fn drop(&mut self) {
        let container = self.container.clone();
        let scope = self.scope.clone();
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(async move {
                let mut scopes = container.scopes.write().await;
                scopes.remove(&scope);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct MockService {
        value: usize,
    }

    #[tokio::test]
    async fn test_singleton() {
        let c = ServiceContainer::new();
        let s = Arc::new(MockService { value: 42 });
        assert!(c
            .register(ServiceScope::Singleton, "MockService", s)
            .await
            .is_ok());
        let r = c
            .resolve::<MockService>(ServiceScope::Singleton)
            .await
            .unwrap();
        assert_eq!(r.value, 42);
    }

    #[tokio::test]
    async fn test_workspace_scope() {
        let c = ServiceContainer::new();
        let s1 = Arc::new(MockService { value: 100 });
        let s2 = Arc::new(MockService { value: 200 });
        let scope1 = ServiceScope::Workspace("w1".into());
        let scope2 = ServiceScope::Workspace("w2".into());

        assert!(c.register(scope1.clone(), "MockService", s1).await.is_ok());
        assert!(c.register(scope2.clone(), "MockService", s2).await.is_ok());
        let r1 = c.resolve::<MockService>(scope1).await.unwrap();
        let r2 = c.resolve::<MockService>(scope2).await.unwrap();
        assert_eq!(r1.value, 100);
        assert_eq!(r2.value, 200);
    }

    #[tokio::test]
    async fn test_scope_guard_cleanup() {
        let c = ServiceContainer::new();
        let scope = ServiceScope::Execution("exec1".into());
        let s = Arc::new(MockService { value: 123 });
        assert!(c.register(scope.clone(), "MockService", s).await.is_ok());

        {
            let _guard = c.clone().create_scope_guard(scope.clone());
            assert!(c.resolve::<MockService>(scope.clone()).await.is_ok());
        } // guard dropped here

        // Yield to allow tokio::spawn to execute the cleanup task
        tokio::task::yield_now().await;
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

        let res = c.resolve::<MockService>(scope.clone()).await;
        assert!(res.is_err());
        assert!(matches!(
            res.unwrap_err(),
            ContainerError::ServiceNotFound(_)
        ));
    }
}
