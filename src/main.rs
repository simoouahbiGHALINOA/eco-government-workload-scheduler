use eco_government_workload_scheduler::{ServiceTask, StaffWindow, schedule};

fn main() {
    let tasks = [
        ServiceTask {
            id: "eligibility-review".into(),
            service: "housing-assistance".into(),
            required_skill: "eligibility".into(),
            duration_minutes: 30,
            deadline_minute: 240,
            priority: 10,
            dependencies: vec![],
        },
        ServiceTask {
            id: "decision-notice".into(),
            service: "housing-assistance".into(),
            required_skill: "casework".into(),
            duration_minutes: 15,
            deadline_minute: 300,
            priority: 8,
            dependencies: vec!["eligibility-review".into()],
        },
    ];
    let staff = [
        StaffWindow {
            staff_id: "analyst-12".into(),
            start_minute: 60,
            end_minute: 240,
            skills: vec!["eligibility".into()],
        },
        StaffWindow {
            staff_id: "caseworker-4".into(),
            start_minute: 60,
            end_minute: 300,
            skills: vec!["casework".into()],
        },
    ];

    match schedule(&tasks, &staff) {
        Ok(plan) => {
            for assignment in plan.scheduled {
                println!(
                    "{}: {} assigned to {} at {}–{}",
                    assignment.service,
                    assignment.task_id,
                    assignment.staff_id,
                    assignment.start_minute,
                    assignment.end_minute
                );
            }
            if !plan.unscheduled.is_empty() {
                eprintln!("Unscheduled work: {:?}", plan.unscheduled);
                std::process::exit(1);
            }
        }
        Err(error) => {
            eprintln!("schedule validation failed: {error:?}");
            std::process::exit(1);
        }
    }
}
