//! PayPal Catalog Products v1 and Subscriptions v1 APIs.
//!
//! - Catalog products: create / list / detail / update
//! - Billing plans: create / list / detail / update / activate / deactivate /
//!   update pricing schemes
//! - Subscriptions: create / detail / update / revise / suspend / cancel /
//!   activate / capture / list transactions

use rspay_core::{Error, Result};
use serde_json::{Value, json};

use crate::client::{PaypalClient, with_query};
use crate::models::{
  Patch, PlanDetail, PlanList, Product, ProductList, RevisedSubscription, SubscriptionDetail,
  SubscriptionTransactions,
};

impl PaypalClient {
  // ------------------------------------------------------------------
  // Catalog products v1
  // ------------------------------------------------------------------

  /// `POST /v1/catalogs/products` — create a catalog product.
  pub async fn create_product(&self, body: Value) -> Result<Product> {
    let value = self.post_json("/v1/catalogs/products", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v1/catalogs/products` — list catalog products.
  ///
  /// Supports `page`, `page_size`, `total_required` query parameters.
  pub async fn list_products(&self, query: &[(&str, &str)]) -> Result<ProductList> {
    let path = with_query("/v1/catalogs/products", query);
    let value = self.get_json(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v1/catalogs/products/{id}` — show product details.
  pub async fn product_detail(&self, product_id: &str, query: &[(&str, &str)]) -> Result<Product> {
    if product_id.trim().is_empty() {
      return Err(Error::invalid_param("product_id must not be empty"));
    }
    let path = with_query(&format!("/v1/catalogs/products/{product_id}"), query);
    let value = self.get_json(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PATCH /v1/catalogs/products/{id}` — update a catalog product.
  pub async fn update_product(&self, product_id: &str, patches: &[Patch]) -> Result<()> {
    if product_id.trim().is_empty() {
      return Err(Error::invalid_param("product_id must not be empty"));
    }
    self
      .patch_no_content(&format!("/v1/catalogs/products/{product_id}"), patches)
      .await
  }

  // ------------------------------------------------------------------
  // Billing plans v1
  // ------------------------------------------------------------------

  /// `POST /v1/billing/plans` — create a billing plan.
  pub async fn create_billing_plan(&self, body: Value) -> Result<PlanDetail> {
    let value = self.post_json("/v1/billing/plans", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v1/billing/plans` — list billing plans.
  ///
  /// Supports `product_id`, `page`, `page_size`, `total_required` query
  /// parameters.
  pub async fn list_billing_plans(&self, query: &[(&str, &str)]) -> Result<PlanList> {
    let path = with_query("/v1/billing/plans", query);
    let value = self.get_json(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v1/billing/plans/{id}` — show billing plan details.
  pub async fn billing_plan_detail(&self, plan_id: &str) -> Result<PlanDetail> {
    if plan_id.trim().is_empty() {
      return Err(Error::invalid_param("plan_id must not be empty"));
    }
    let value = self.get_json(&format!("/v1/billing/plans/{plan_id}")).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PATCH /v1/billing/plans/{id}` — update a billing plan.
  pub async fn update_billing_plan(&self, plan_id: &str, patches: &[Patch]) -> Result<()> {
    if plan_id.trim().is_empty() {
      return Err(Error::invalid_param("plan_id must not be empty"));
    }
    self
      .patch_no_content(&format!("/v1/billing/plans/{plan_id}"), patches)
      .await
  }

  /// `POST /v1/billing/plans/{id}/activate` — activate a billing plan.
  pub async fn activate_billing_plan(&self, plan_id: &str) -> Result<()> {
    if plan_id.trim().is_empty() {
      return Err(Error::invalid_param("plan_id must not be empty"));
    }
    self
      .post_no_content(&format!("/v1/billing/plans/{plan_id}/activate"), None)
      .await
  }

  /// `POST /v1/billing/plans/{id}/deactivate` — deactivate a billing plan.
  pub async fn deactivate_billing_plan(&self, plan_id: &str) -> Result<()> {
    if plan_id.trim().is_empty() {
      return Err(Error::invalid_param("plan_id must not be empty"));
    }
    self
      .post_no_content(&format!("/v1/billing/plans/{plan_id}/deactivate"), None)
      .await
  }

  /// `POST /v1/billing/plans/{id}/update-pricing-schemes` — update plan
  /// pricing schemes.
  pub async fn update_billing_plan_pricing(&self, plan_id: &str, body: Value) -> Result<()> {
    if plan_id.trim().is_empty() {
      return Err(Error::invalid_param("plan_id must not be empty"));
    }
    self
      .post_no_content(
        &format!("/v1/billing/plans/{plan_id}/update-pricing-schemes"),
        Some(body),
      )
      .await
  }

  // ------------------------------------------------------------------
  // Subscriptions v1
  // ------------------------------------------------------------------

  /// `POST /v1/billing/subscriptions` — create a subscription.
  pub async fn create_subscription(&self, body: Value) -> Result<SubscriptionDetail> {
    let value = self.post_json("/v1/billing/subscriptions", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v1/billing/subscriptions/{id}` — show subscription details.
  ///
  /// Supports the `fields` query parameter (e.g. `plan.last_payment`).
  pub async fn subscription_detail(
    &self,
    subscription_id: &str,
    query: &[(&str, &str)],
  ) -> Result<SubscriptionDetail> {
    if subscription_id.trim().is_empty() {
      return Err(Error::invalid_param("subscription_id must not be empty"));
    }
    let path = with_query(&format!("/v1/billing/subscriptions/{subscription_id}"), query);
    let value = self.get_json(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PATCH /v1/billing/subscriptions/{id}` — update a subscription.
  pub async fn update_subscription(&self, subscription_id: &str, patches: &[Patch]) -> Result<()> {
    if subscription_id.trim().is_empty() {
      return Err(Error::invalid_param("subscription_id must not be empty"));
    }
    self
      .patch_no_content(&format!("/v1/billing/subscriptions/{subscription_id}"), patches)
      .await
  }

  /// `POST /v1/billing/subscriptions/{id}/revise` — revise the plan or
  /// quantity of a subscription.
  pub async fn revise_subscription(&self, subscription_id: &str, body: Value) -> Result<RevisedSubscription> {
    if subscription_id.trim().is_empty() {
      return Err(Error::invalid_param("subscription_id must not be empty"));
    }
    let value = self
      .post_json(
        &format!("/v1/billing/subscriptions/{subscription_id}/revise"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v1/billing/subscriptions/{id}/suspend` — suspend a subscription.
  pub async fn suspend_subscription(&self, subscription_id: &str, reason: &str) -> Result<()> {
    if subscription_id.trim().is_empty() {
      return Err(Error::invalid_param("subscription_id must not be empty"));
    }
    self
      .post_no_content(
        &format!("/v1/billing/subscriptions/{subscription_id}/suspend"),
        Some(json!({ "reason": reason })),
      )
      .await
  }

  /// `POST /v1/billing/subscriptions/{id}/cancel` — cancel a subscription.
  pub async fn cancel_subscription(&self, subscription_id: &str, reason: &str) -> Result<()> {
    if subscription_id.trim().is_empty() {
      return Err(Error::invalid_param("subscription_id must not be empty"));
    }
    self
      .post_no_content(
        &format!("/v1/billing/subscriptions/{subscription_id}/cancel"),
        Some(json!({ "reason": reason })),
      )
      .await
  }

  /// `POST /v1/billing/subscriptions/{id}/activate` — activate a subscription.
  pub async fn activate_subscription(&self, subscription_id: &str, reason: &str) -> Result<()> {
    if subscription_id.trim().is_empty() {
      return Err(Error::invalid_param("subscription_id must not be empty"));
    }
    self
      .post_no_content(
        &format!("/v1/billing/subscriptions/{subscription_id}/activate"),
        Some(json!({ "reason": reason })),
      )
      .await
  }

  /// `POST /v1/billing/subscriptions/{id}/capture` — capture an authorized
  /// payment on a subscription.
  pub async fn capture_subscription(&self, subscription_id: &str, body: Value) -> Result<()> {
    if subscription_id.trim().is_empty() {
      return Err(Error::invalid_param("subscription_id must not be empty"));
    }
    self
      .post_accepted(
        &format!("/v1/billing/subscriptions/{subscription_id}/capture"),
        body,
      )
      .await?;
    Ok(())
  }

  /// `GET /v1/billing/subscriptions/{id}/transactions` — list transactions
  /// for a subscription.
  pub async fn subscription_transactions(
    &self,
    subscription_id: &str,
    start_time: &str,
    end_time: &str,
  ) -> Result<SubscriptionTransactions> {
    if subscription_id.trim().is_empty() {
      return Err(Error::invalid_param("subscription_id must not be empty"));
    }
    if start_time.trim().is_empty() || end_time.trim().is_empty() {
      return Err(Error::invalid_param("start_time and end_time must not be empty"));
    }
    let path = with_query(
      &format!("/v1/billing/subscriptions/{subscription_id}/transactions"),
      &[("start_time", start_time), ("end_time", end_time)],
    );
    let value = self.get_json(&path).await?;
    Ok(serde_json::from_value(value)?)
  }
}
