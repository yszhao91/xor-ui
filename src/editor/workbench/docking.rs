//! 面板停靠装配；行为分属唯一职责叶。
use super::*;
mod commands;
mod geometry;
mod reset;
#[cfg(test)]
mod sidebar_regression_tests;
#[cfg(test)]
mod tests;
mod transfer;
mod transfer_batch;
mod visibility;

#[cfg(test)]
mod transfer_runtime_tests;
