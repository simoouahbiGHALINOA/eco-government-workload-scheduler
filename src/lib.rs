use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceTask {
    pub id: String,
    pub service: String,
    pub required_skill: String,
    pub duration_minutes: u64,
    pub deadline_minute: u64,
    pub priority: u32,
    pub dependencies: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffWindow {
    pub staff_id: String,
    pub start_minute: u64,
    pub end_minute: u64,
    pub skills: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledTask {
    pub task_id: String,
    pub service: String,
    pub staff_id: String,
    pub start_minute: u64,
    pub end_minute: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnscheduledReason {
    DependencyUnscheduled,
    NoQualifiedStaff,
    NoStaffWindowBeforeDeadline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnscheduledTask {
    pub task_id: String,
    pub reason: UnscheduledReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub scheduled: Vec<ScheduledTask>,
    pub unscheduled: Vec<UnscheduledTask>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    EmptyTaskId,
    EmptyService(String),
    EmptyRequiredSkill(String),
    DuplicateTaskId(String),
    DuplicateDependency {
        task_id: String,
        dependency_id: String,
    },
    UnknownDependency {
        task_id: String,
        dependency_id: String,
    },
    SelfDependency(String),
    DependencyCycle,
    InvalidDuration(String),
    EmptyStaffId,
    EmptyStaffSkill(String),
    InvalidStaffWindow(String),
    ConflictingStaffWindows(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Reservation {
    start_minute: u64,
    end_minute: u64,
}

pub fn schedule(
    tasks: &[ServiceTask],
    staff_windows: &[StaffWindow],
) -> Result<Schedule, ScheduleError> {
    let task_by_id = validate_tasks(tasks)?;
    validate_staff_windows(staff_windows)?;

    let mut pending: BTreeSet<String> = task_by_id.keys().cloned().collect();
    let mut resolved = BTreeSet::new();
    let mut completed_at = BTreeMap::new();
    let mut reservations: BTreeMap<String, Vec<Reservation>> = BTreeMap::new();
    let mut result = Schedule {
        scheduled: Vec::new(),
        unscheduled: Vec::new(),
    };

    while !pending.is_empty() {
        let next_id = pending
            .iter()
            .filter_map(|task_id| {
                let task = task_by_id.get(task_id)?;
                task.dependencies
                    .iter()
                    .all(|dependency| resolved.contains(dependency))
                    .then_some(task_id)
            })
            .min_by(|left, right| {
                let left_task = task_by_id.get(*left).expect("validated task");
                let right_task = task_by_id.get(*right).expect("validated task");
                left_task
                    .deadline_minute
                    .cmp(&right_task.deadline_minute)
                    .then_with(|| right_task.priority.cmp(&left_task.priority))
                    .then_with(|| left_task.id.cmp(&right_task.id))
            })
            .cloned()
            .ok_or(ScheduleError::DependencyCycle)?;

        pending.remove(&next_id);
        let task = task_by_id.get(&next_id).expect("validated task");

        if task
            .dependencies
            .iter()
            .any(|dependency| !completed_at.contains_key(dependency))
        {
            result.unscheduled.push(UnscheduledTask {
                task_id: task.id.clone(),
                reason: UnscheduledReason::DependencyUnscheduled,
            });
            resolved.insert(task.id.clone());
            continue;
        }

        let earliest_start = task
            .dependencies
            .iter()
            .filter_map(|dependency| completed_at.get(dependency))
            .copied()
            .max()
            .unwrap_or(0);
        let mut matching_staff = false;
        let mut best: Option<(u64, String, u64)> = None;

        for window in staff_windows.iter().filter(|window| {
            window
                .skills
                .iter()
                .any(|skill| skill == &task.required_skill)
        }) {
            matching_staff = true;
            let mut candidate = window.start_minute.max(earliest_start);
            let staff_reservations = reservations.get(&window.staff_id);

            while let Some(end_minute) = candidate.checked_add(task.duration_minutes) {
                if end_minute > window.end_minute || end_minute > task.deadline_minute {
                    break;
                }

                let collision = staff_reservations.and_then(|items| {
                    items.iter().find(|reservation| {
                        candidate < reservation.end_minute && end_minute > reservation.start_minute
                    })
                });
                if let Some(reservation) = collision {
                    candidate = reservation.end_minute;
                    continue;
                }

                let option = (candidate, window.staff_id.clone(), end_minute);
                if best
                    .as_ref()
                    .map(|current| (&option.0, &option.1) < (&current.0, &current.1))
                    .unwrap_or(true)
                {
                    best = Some(option);
                }
                break;
            }
        }

        if let Some((start_minute, staff_id, end_minute)) = best {
            reservations
                .entry(staff_id.clone())
                .or_default()
                .push(Reservation {
                    start_minute,
                    end_minute,
                });
            completed_at.insert(task.id.clone(), end_minute);
            result.scheduled.push(ScheduledTask {
                task_id: task.id.clone(),
                service: task.service.clone(),
                staff_id,
                start_minute,
                end_minute,
            });
        } else {
            result.unscheduled.push(UnscheduledTask {
                task_id: task.id.clone(),
                reason: if matching_staff {
                    UnscheduledReason::NoStaffWindowBeforeDeadline
                } else {
                    UnscheduledReason::NoQualifiedStaff
                },
            });
        }
        resolved.insert(task.id.clone());
    }

    Ok(result)
}

fn validate_tasks(tasks: &[ServiceTask]) -> Result<BTreeMap<String, &ServiceTask>, ScheduleError> {
    let mut task_by_id = BTreeMap::new();
    for task in tasks {
        if task.id.trim().is_empty() {
            return Err(ScheduleError::EmptyTaskId);
        }
        if task.service.trim().is_empty() {
            return Err(ScheduleError::EmptyService(task.id.clone()));
        }
        if task.required_skill.trim().is_empty() {
            return Err(ScheduleError::EmptyRequiredSkill(task.id.clone()));
        }
        if task.duration_minutes == 0 {
            return Err(ScheduleError::InvalidDuration(task.id.clone()));
        }
        if task_by_id.insert(task.id.clone(), task).is_some() {
            return Err(ScheduleError::DuplicateTaskId(task.id.clone()));
        }
    }

    for task in tasks {
        let mut dependencies = BTreeSet::new();
        for dependency in &task.dependencies {
            if !dependencies.insert(dependency) {
                return Err(ScheduleError::DuplicateDependency {
                    task_id: task.id.clone(),
                    dependency_id: dependency.clone(),
                });
            }
            if dependency == &task.id {
                return Err(ScheduleError::SelfDependency(task.id.clone()));
            }
            if !task_by_id.contains_key(dependency) {
                return Err(ScheduleError::UnknownDependency {
                    task_id: task.id.clone(),
                    dependency_id: dependency.clone(),
                });
            }
        }
    }
    Ok(task_by_id)
}

fn validate_staff_windows(windows: &[StaffWindow]) -> Result<(), ScheduleError> {
    let mut by_staff: BTreeMap<&str, Vec<&StaffWindow>> = BTreeMap::new();
    for window in windows {
        if window.staff_id.trim().is_empty() {
            return Err(ScheduleError::EmptyStaffId);
        }
        if window.start_minute >= window.end_minute {
            return Err(ScheduleError::InvalidStaffWindow(window.staff_id.clone()));
        }
        if window.skills.iter().any(|skill| skill.trim().is_empty()) {
            return Err(ScheduleError::EmptyStaffSkill(window.staff_id.clone()));
        }
        by_staff.entry(&window.staff_id).or_default().push(window);
    }

    for (staff_id, staff_windows) in &mut by_staff {
        staff_windows.sort_by_key(|window| window.start_minute);
        if staff_windows
            .windows(2)
            .any(|pair| pair[1].start_minute < pair[0].end_minute)
        {
            return Err(ScheduleError::ConflictingStaffWindows(
                (*staff_id).to_owned(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{ScheduleError, ServiceTask, StaffWindow, UnscheduledReason, schedule};

    fn task(id: &str, duration: u64, deadline: u64, dependencies: &[&str]) -> ServiceTask {
        ServiceTask {
            id: id.into(),
            service: "permit".into(),
            required_skill: "review".into(),
            duration_minutes: duration,
            deadline_minute: deadline,
            priority: 1,
            dependencies: dependencies.iter().map(|value| (*value).into()).collect(),
        }
    }

    fn window(staff: &str, start: u64, end: u64, skills: &[&str]) -> StaffWindow {
        StaffWindow {
            staff_id: staff.into(),
            start_minute: start,
            end_minute: end,
            skills: skills.iter().map(|value| (*value).into()).collect(),
        }
    }

    #[test]
    fn schedules_dependencies_after_predecessors_and_respects_deadlines() {
        let plan = schedule(
            &[
                task("publish", 15, 50, &["review"]),
                task("review", 20, 35, &[]),
            ],
            &[window("analyst-a", 0, 60, &["review"])],
        )
        .expect("valid schedule");

        assert_eq!(plan.scheduled[0].task_id, "review");
        assert_eq!(
            (plan.scheduled[0].start_minute, plan.scheduled[0].end_minute),
            (0, 20)
        );
        assert_eq!(plan.scheduled[1].task_id, "publish");
        assert_eq!(
            (plan.scheduled[1].start_minute, plan.scheduled[1].end_minute),
            (20, 35)
        );
        assert!(plan.unscheduled.is_empty());
    }

    #[test]
    fn assigns_concurrent_work_to_distinct_staff_and_rejects_window_conflicts() {
        let plan = schedule(
            &[task("a", 20, 30, &[]), task("b", 20, 30, &[])],
            &[
                window("analyst-a", 0, 30, &["review"]),
                window("analyst-b", 0, 30, &["review"]),
            ],
        )
        .expect("valid schedule");
        assert_ne!(plan.scheduled[0].staff_id, plan.scheduled[1].staff_id);

        assert_eq!(
            schedule(
                &[task("a", 10, 30, &[])],
                &[
                    window("analyst-a", 0, 20, &["review"]),
                    window("analyst-a", 10, 30, &["review"]),
                ],
            ),
            Err(ScheduleError::ConflictingStaffWindows("analyst-a".into()))
        );
    }

    #[test]
    fn explains_unstaffed_and_blocked_tasks() {
        let plan = schedule(
            &[
                task("first", 40, 20, &[]),
                task("second", 5, 50, &["first"]),
                ServiceTask {
                    required_skill: "legal".into(),
                    ..task("third", 5, 50, &[])
                },
            ],
            &[window("analyst-a", 0, 60, &["review"])],
        )
        .expect("valid input");
        assert_eq!(
            plan.unscheduled[0].reason,
            UnscheduledReason::NoStaffWindowBeforeDeadline
        );
        assert_eq!(
            plan.unscheduled[1].reason,
            UnscheduledReason::DependencyUnscheduled
        );
        assert_eq!(
            plan.unscheduled[2].reason,
            UnscheduledReason::NoQualifiedStaff
        );
    }

    #[test]
    fn rejects_unknown_dependencies_and_cycles() {
        assert_eq!(
            schedule(&[task("a", 1, 10, &["missing"])], &[]),
            Err(ScheduleError::UnknownDependency {
                task_id: "a".into(),
                dependency_id: "missing".into(),
            })
        );
        assert_eq!(
            schedule(&[task("a", 1, 10, &["b"]), task("b", 1, 10, &["a"])], &[],),
            Err(ScheduleError::DependencyCycle)
        );
    }
}
