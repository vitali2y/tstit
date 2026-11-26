use log::{debug, error};
use std::{
    env,
    error::Error,
    process::{Command, Output},
};

use crate::{engine::EngineError, plan::TestPlan};

pub fn execute(plan: &TestPlan) -> Result<Output, Box<dyn Error>> {
    let executor = plan.plan.executor.as_str();
    debug!("using {executor} executor");

    match executor {
        "curl" | "" => execute_curl(plan),
        _ => Err(Box::new(EngineError::ExecutionFailed(format!(
            "unsupported {executor} executor"
        )))),
    }
}

fn execute_curl(plan: &TestPlan) -> Result<Output, Box<dyn Error>> {
    let mut cmd = Command::new(&plan.plan.executor);
    let mut cmd = cmd
        .arg("-sS")
        .arg("-X")
        .arg(plan.input.method.as_deref().unwrap_or_default())
        .arg("-d")
        .arg(plan.input.json.as_deref().unwrap_or(""))
        .arg("-H")
        .arg("Content-Type:application/json");

    cmd = if let Ok(token) = env::var("TSTIT_TKN") {
        cmd.arg("-H").arg(format!("Authorization:{}", token))
    } else {
        cmd
    };

    let url = format!(
        "{}{}",
        env::var("TSTIT_URL").map_err(|_| "TSTIT_URL env var is not set!")?,
        plan.input.url
    );
    let cmd = cmd.arg(url);

    debug!("executing command: {:?}", cmd);
    let output = cmd.output()?;
    debug!("output: {output:?}");

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        error!("command failed: {}", stderr);
        return Err(Box::new(EngineError::ExecutionFailed(format!(
            "command failed with status: {}",
            output.status
        ))));
    }

    debug!("command completed with: {}", output.status);
    Ok(output)
}
