use sqlx::{PgPool, query, Error};

struct DatabaseConnector {
    pool: PgPool,
}

impl DatabaseConnector {
    // Создание нового экземпляра с подключением к базе данных
    pub async fn new() -> Result<Self, Error> {
        // Читаем строку подключения из переменной окружения
        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set in .env file");

        // Подключаемся к базе данных
        let pool = PgPool::connect(&database_url).await?;

        Ok(Self { pool })
    }

    // Функция для выполнения запроса и получения одного результата
    pub async fn fetch_one<T>(&self, query_str: &str) -> Result<T, Error>
    where
        T: sqlx::FromRow,
    {
        let result: T = sqlx::query_as(query_str)
            .fetch_one(&self.pool)
            .await?;
        Ok(result)
    }

    // Функция для выполнения запроса и получения всех результатов
    pub async fn fetch_all<T>(&self, query_str: &str) -> Result<Vec<T>, Error>
    where
        T: sqlx::FromRow,
    {
        let results: Vec<T> = sqlx::query_as(query_str)
            .fetch_all(&self.pool)
            .await?;
        Ok(results)
    }

    // Функция для выполнения запроса вставки
    pub async fn insert(&self, query_str: &str, params: &[&(dyn sqlx::Encode<'_, sqlx::Postgres> + sqlx::Type)]) -> Result<u64, Error> {
        let result = sqlx::query(query_str)
            .bind(params)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }
}