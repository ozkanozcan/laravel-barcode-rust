use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::barcode::Barcode;
use crate::integration::config::BarcodeConfig;
use crate::options::Symbology;

/// Hands out [`Barcode`] builders that start from the `barcode` config section.
///
/// Resolve it with `Inject<BarcodeFactory>` or `laravel::resolve::<BarcodeFactory>().await?`.
#[derive(Debug, Clone)]
pub struct BarcodeFactory {
    defaults: Barcode,
}

impl BarcodeFactory {
    /// A factory whose builders start from `defaults`.
    #[must_use]
    pub const fn new(defaults: Barcode) -> Self {
        Self { defaults }
    }

    /// A new builder with the configured defaults and symbology.
    #[must_use]
    pub fn make(&self) -> Barcode {
        self.defaults.clone()
    }

    /// A new builder with the configured defaults and another symbology.
    #[must_use]
    pub fn make_for(&self, symbology: Symbology) -> Barcode {
        self.defaults.clone().symbology(symbology)
    }
}

/// Registers the `barcode` config section, the [`BarcodeFactory`] singleton and, with the
/// `minijinja` feature, the `barcode(..)` and `barcode_uri(..)` view functions.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_barcode::BarcodeServiceProvider);
/// })
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct BarcodeServiceProvider;

impl ServiceProvider for BarcodeServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        #[cfg(feature = "minijinja")]
        {
            let defaults = app.config().section::<BarcodeConfig>().builder();

            app.views()
                .minijinja(move |environment| crate::integration::view::install(environment, &defaults));
        }

        app.singleton(async |app| {
            let settings = app.config().section::<BarcodeConfig>();

            Ok(BarcodeFactory::new(settings.builder()))
        });
    }
}
