#[cfg(test)]
mod tests {
    use crate::api::ApiError;
    use shared::*;
    use uuid::Uuid;

    fn create_test_project_id() -> Uuid {
        Uuid::new_v4()
    }

    fn create_test_task() -> Task {
        Task {
            id: Uuid::new_v4(),
            project_id: create_test_project_id(),
            epic_id: Some(Uuid::new_v4()),
            feature_id: Some(Uuid::new_v4()),
            user_story_id: Some(Uuid::new_v4()),
            title: "Test Task".to_string(),
            description: Some("Test task description".to_string()),
            status: TaskStatus::New,
            priority: TaskPriority::High,
            estimated_hours: Some(8.0),
            actual_hours: None,
            tags: vec!["test".to_string(), "frontend".to_string()],
            assigned_tools: vec!["dioxus".to_string()],
            assigned_mcp_servers: vec![],
            created_at_ms: 1234567890000,
            updated_at_ms: 1234567890000,
        }
    }

    fn create_test_epic() -> Epic {
        Epic {
            id: Uuid::new_v4(),
            project_id: create_test_project_id(),
            title: "Test Epic".to_string(),
            description: Some("Test epic description".to_string()),
            status: TaskStatus::New,
            priority: TaskPriority::High,
            created_at_ms: 1234567890000,
            updated_at_ms: 1234567890000,
        }
    }

    fn create_test_feature() -> Feature {
        Feature {
            id: Uuid::new_v4(),
            epic_id: Uuid::new_v4(),
            project_id: create_test_project_id(),
            title: "Test Feature".to_string(),
            description: Some("Test feature description".to_string()),
            status: TaskStatus::New,
            priority: TaskPriority::High,
            created_at_ms: 1234567890000,
            updated_at_ms: 1234567890000,
        }
    }

    fn create_test_user_story() -> UserStory {
        UserStory {
            id: Uuid::new_v4(),
            feature_id: Uuid::new_v4(),
            project_id: create_test_project_id(),
            title: "Test User Story".to_string(),
            description: "As a user, I want to test".to_string(),
            acceptance_criteria: Some("- Criteria 1\n- Criteria 2".to_string()),
            status: TaskStatus::New,
            priority: TaskPriority::High,
            story_points: Some(5),
            created_at_ms: 1234567890000,
            updated_at_ms: 1234567890000,
        }
    }

    mod serialization_tests {
        use super::*;

        #[test]
        fn test_task_serialization() {
            let task = create_test_task();
            let serialized = serde_json::to_string(&task).unwrap();
            let deserialized: Task = serde_json::from_str(&serialized).unwrap();

            assert_eq!(task.id, deserialized.id);
            assert_eq!(task.title, deserialized.title);
            assert_eq!(task.status, deserialized.status);
            assert_eq!(task.priority, deserialized.priority);
            assert_eq!(task.estimated_hours, deserialized.estimated_hours);
        }

        #[test]
        fn test_epic_serialization() {
            let epic = create_test_epic();
            let serialized = serde_json::to_string(&epic).unwrap();
            let deserialized: Epic = serde_json::from_str(&serialized).unwrap();

            assert_eq!(epic.id, deserialized.id);
            assert_eq!(epic.title, deserialized.title);
            assert_eq!(epic.status, deserialized.status);
        }

        #[test]
        fn test_feature_serialization() {
            let feature = create_test_feature();
            let serialized = serde_json::to_string(&feature).unwrap();
            let deserialized: Feature = serde_json::from_str(&serialized).unwrap();

            assert_eq!(feature.id, deserialized.id);
            assert_eq!(feature.title, deserialized.title);
            assert_eq!(feature.epic_id, deserialized.epic_id);
        }

        #[test]
        fn test_user_story_serialization() {
            let user_story = create_test_user_story();
            let serialized = serde_json::to_string(&user_story).unwrap();
            let deserialized: UserStory = serde_json::from_str(&serialized).unwrap();

            assert_eq!(user_story.id, deserialized.id);
            assert_eq!(user_story.title, deserialized.title);
            assert_eq!(user_story.story_points, deserialized.story_points);
        }

        #[test]
        fn test_create_task_request_serialization() {
            let request = CreateTaskRequest {
                project_id: create_test_project_id(),
                epic_id: Some(Uuid::new_v4()),
                feature_id: Some(Uuid::new_v4()),
                user_story_id: Some(Uuid::new_v4()),
                title: "New Task".to_string(),
                description: Some("Task description".to_string()),
                priority: TaskPriority::High,
                estimated_hours: Some(8.0),
                tags: vec!["frontend".to_string()],
                assigned_tools: vec!["dioxus".to_string()],
                assigned_mcp_servers: vec![],
            };

            let serialized = serde_json::to_string(&request).unwrap();
            let deserialized: CreateTaskRequest = serde_json::from_str(&serialized).unwrap();

            assert_eq!(request.title, deserialized.title);
            assert_eq!(request.priority, deserialized.priority);
            assert_eq!(request.estimated_hours, deserialized.estimated_hours);
        }

        #[test]
        fn test_update_task_request_serialization() {
            let request = UpdateTaskRequest {
                title: Some("Updated Task".to_string()),
                description: Some("Updated description".to_string()),
                status: Some(TaskStatus::InProgress),
                priority: None,
                estimated_hours: None,
                actual_hours: Some(4.5),
                tags: Some(vec!["updated".to_string()]),
                assigned_tools: None,
                assigned_mcp_servers: None,
            };

            let serialized = serde_json::to_string(&request).unwrap();
            let deserialized: UpdateTaskRequest = serde_json::from_str(&serialized).unwrap();

            assert_eq!(request.title, deserialized.title);
            assert_eq!(request.status, deserialized.status);
            assert_eq!(request.actual_hours, deserialized.actual_hours);
            assert!(request.priority.is_none());
        }

        #[test]
        fn test_prd_document_serialization() {
            let prd = PRDDocument {
                id: Uuid::new_v4(),
                project_id: create_test_project_id(),
                title: "Test PRD".to_string(),
                content: "Test PRD content".to_string(),
                version: 1,
                created_at_ms: 1234567890000,
                updated_at_ms: 1234567890000,
            };

            let serialized = serde_json::to_string(&prd).unwrap();
            let deserialized: PRDDocument = serde_json::from_str(&serialized).unwrap();

            assert_eq!(prd.id, deserialized.id);
            assert_eq!(prd.title, deserialized.title);
            assert_eq!(prd.version, deserialized.version);
        }

        #[test]
        fn test_planning_message_serialization() {
            let message = PlanningMessage {
                id: Uuid::new_v4(),
                role: ChatRole::User,
                content: "Test question".to_string(),
                question_type: Some("goal".to_string()),
                answer: None,
                created_at_ms: 1234567890000,
            };

            let serialized = serde_json::to_string(&message).unwrap();
            let deserialized: PlanningMessage = serde_json::from_str(&serialized).unwrap();

            assert_eq!(message.id, deserialized.id);
            assert_eq!(message.role, deserialized.role);
            assert_eq!(message.question_type, deserialized.question_type);
        }

        #[test]
        fn test_planning_conversation_serialization() {
            let conversation = PlanningConversation {
                id: Uuid::new_v4(),
                project_id: create_test_project_id(),
                messages: vec![
                    PlanningMessage {
                        id: Uuid::new_v4(),
                        role: ChatRole::System,
                        content: "System prompt".to_string(),
                        question_type: None,
                        answer: None,
                        created_at_ms: 1234567890000,
                    },
                    PlanningMessage {
                        id: Uuid::new_v4(),
                        role: ChatRole::User,
                        content: "User question".to_string(),
                        question_type: Some("goal".to_string()),
                        answer: None,
                        created_at_ms: 1234567890000,
                    },
                ],
                created_at_ms: 1234567890000,
                updated_at_ms: 1234567890000,
            };

            let serialized = serde_json::to_string(&conversation).unwrap();
            let deserialized: PlanningConversation = serde_json::from_str(&serialized).unwrap();

            assert_eq!(conversation.id, deserialized.id);
            assert_eq!(conversation.messages.len(), deserialized.messages.len());
            assert_eq!(conversation.messages[0].role, deserialized.messages[0].role);
        }

        #[test]
        fn test_get_planning_board_response_serialization() {
            let response = GetPlanningBoardResponse {
                epics: vec![create_test_epic()],
                features: vec![create_test_feature()],
                user_stories: vec![create_test_user_story()],
                tasks: vec![create_test_task()],
            };

            let serialized = serde_json::to_string(&response).unwrap();
            let deserialized: GetPlanningBoardResponse = serde_json::from_str(&serialized).unwrap();

            assert_eq!(response.epics.len(), deserialized.epics.len());
            assert_eq!(response.features.len(), deserialized.features.len());
            assert_eq!(response.user_stories.len(), deserialized.user_stories.len());
            assert_eq!(response.tasks.len(), deserialized.tasks.len());
        }
    }

    mod validation_tests {
        use super::*;

        #[test]
        fn test_task_required_fields() {
            let task = create_test_task();
            assert!(!task.id.is_nil());
            assert!(!task.title.is_empty());
            assert!(!task.project_id.is_nil());
        }

        #[test]
        fn test_epic_required_fields() {
            let epic = create_test_epic();
            assert!(!epic.id.is_nil());
            assert!(!epic.title.is_empty());
            assert!(!epic.project_id.is_nil());
        }

        #[test]
        fn test_feature_required_fields() {
            let feature = create_test_feature();
            assert!(!feature.id.is_nil());
            assert!(!feature.title.is_empty());
            assert!(!feature.epic_id.is_nil());
            assert!(!feature.project_id.is_nil());
        }

        #[test]
        fn test_user_story_required_fields() {
            let user_story = create_test_user_story();
            assert!(!user_story.id.is_nil());
            assert!(!user_story.title.is_empty());
            assert!(!user_story.description.is_empty());
            assert!(!user_story.feature_id.is_nil());
            assert!(!user_story.project_id.is_nil());
        }

        #[test]
        fn test_create_task_request_required_fields() {
            let request = CreateTaskRequest {
                project_id: create_test_project_id(),
                epic_id: Some(Uuid::new_v4()),
                feature_id: Some(Uuid::new_v4()),
                user_story_id: Some(Uuid::new_v4()),
                title: "Test Task".to_string(),
                description: Some("Description".to_string()),
                priority: TaskPriority::High,
                estimated_hours: Some(8.0),
                tags: vec![],
                assigned_tools: vec![],
                assigned_mcp_servers: vec![],
            };

            assert!(!request.project_id.is_nil());
            assert!(!request.title.is_empty());
        }

        #[test]
        fn test_task_status_transitions() {
            let statuses = [
                TaskStatus::New,
                TaskStatus::InProgress,
                TaskStatus::Blocked,
                TaskStatus::Completed,
                TaskStatus::Cancelled,
            ];

            for status in statuses {
                let serialized = serde_json::to_string(&status).unwrap();
                let deserialized: TaskStatus = serde_json::from_str(&serialized).unwrap();
                assert_eq!(status, deserialized);
            }
        }

        #[test]
        fn test_task_priority_levels() {
            let priorities = [
                TaskPriority::Low,
                TaskPriority::Medium,
                TaskPriority::High,
                TaskPriority::Critical,
            ];

            for priority in priorities {
                let serialized = serde_json::to_string(&priority).unwrap();
                let deserialized: TaskPriority = serde_json::from_str(&serialized).unwrap();
                assert_eq!(priority, deserialized);
            }
        }

        #[test]
        fn test_planning_state_transitions() {
            let states = [
                PlanningState::Overview,
                PlanningState::Planning,
                PlanningState::Breakdown,
                PlanningState::Implementation,
            ];

            for state in states {
                let serialized = serde_json::to_string(&state).unwrap();
                let deserialized: PlanningState = serde_json::from_str(&serialized).unwrap();
                assert_eq!(state, deserialized);
            }
        }
    }

    mod relationship_tests {
        use super::*;

        #[test]
        fn test_task_epic_relationship() {
            let epic_id = Uuid::new_v4();
            let task = Task {
                epic_id: Some(epic_id),
                ..create_test_task()
            };

            assert_eq!(task.epic_id, Some(epic_id));
        }

        #[test]
        fn test_feature_epic_relationship() {
            let epic_id = Uuid::new_v4();
            let feature = Feature {
                epic_id,
                ..create_test_feature()
            };

            assert_eq!(feature.epic_id, epic_id);
        }

        #[test]
        fn test_user_story_feature_relationship() {
            let feature_id = Uuid::new_v4();
            let user_story = UserStory {
                feature_id,
                ..create_test_user_story()
            };

            assert_eq!(user_story.feature_id, feature_id);
        }

        #[test]
        fn test_task_feature_relationship() {
            let feature_id = Uuid::new_v4();
            let task = Task {
                feature_id: Some(feature_id),
                ..create_test_task()
            };

            assert_eq!(task.feature_id, Some(feature_id));
        }

        #[test]
        fn test_task_user_story_relationship() {
            let user_story_id = Uuid::new_v4();
            let task = Task {
                user_story_id: Some(user_story_id),
                ..create_test_task()
            };

            assert_eq!(task.user_story_id, Some(user_story_id));
        }

        #[test]
        fn test_all_tasks_belong_to_project() {
            let project_id = create_test_project_id();
            let task = Task {
                project_id,
                ..create_test_task()
            };

            assert_eq!(task.project_id, project_id);
        }

        #[test]
        fn test_all_epics_belong_to_project() {
            let project_id = create_test_project_id();
            let epic = Epic {
                project_id,
                ..create_test_epic()
            };

            assert_eq!(epic.project_id, project_id);
        }

        #[test]
        fn test_all_features_belong_to_project() {
            let project_id = create_test_project_id();
            let feature = Feature {
                project_id,
                ..create_test_feature()
            };

            assert_eq!(feature.project_id, project_id);
        }

        #[test]
        fn test_all_user_stories_belong_to_project() {
            let project_id = create_test_project_id();
            let user_story = UserStory {
                project_id,
                ..create_test_user_story()
            };

            assert_eq!(user_story.project_id, project_id);
        }
    }

    mod update_request_tests {
        use super::*;

        #[test]
        fn test_update_task_request_partial_updates() {
            let request = UpdateTaskRequest {
                title: Some("New Title".to_string()),
                description: None,
                status: Some(TaskStatus::InProgress),
                priority: None,
                estimated_hours: None,
                actual_hours: None,
                tags: None,
                assigned_tools: None,
                assigned_mcp_servers: None,
            };

            assert!(request.title.is_some());
            assert!(request.status.is_some());
            assert!(request.description.is_none());
            assert!(request.priority.is_none());
        }

        #[test]
        fn test_update_epic_request_partial_updates() {
            let request = UpdateEpicRequest {
                title: Some("New Title".to_string()),
                description: None,
                status: Some(TaskStatus::Completed),
                priority: None,
            };

            assert!(request.title.is_some());
            assert!(request.status.is_some());
            assert!(request.description.is_none());
            assert!(request.priority.is_none());
        }

        #[test]
        fn test_update_feature_request_partial_updates() {
            let request = UpdateFeatureRequest {
                title: Some("New Title".to_string()),
                description: None,
                status: Some(TaskStatus::Completed),
                priority: None,
            };

            assert!(request.title.is_some());
            assert!(request.status.is_some());
            assert!(request.description.is_none());
            assert!(request.priority.is_none());
        }

        #[test]
        fn test_update_user_story_request_partial_updates() {
            let request = UpdateUserStoryRequest {
                title: Some("New Title".to_string()),
                description: None,
                acceptance_criteria: Some("New criteria".to_string()),
                status: Some(TaskStatus::Completed),
                priority: None,
                story_points: None,
            };

            assert!(request.title.is_some());
            assert!(request.acceptance_criteria.is_some());
            assert!(request.status.is_some());
            assert!(request.description.is_none());
            assert!(request.priority.is_none());
        }

        #[test]
        fn test_update_prd_request_partial_updates() {
            let request = UpdatePRDRequest {
                title: None,
                content: Some("New content".to_string()),
            };

            assert!(request.content.is_some());
            assert!(request.title.is_none());
        }
    }

    mod planning_specific_tests {
        use super::*;

        #[test]
        fn test_planning_message_with_question_type() {
            let message = PlanningMessage {
                id: Uuid::new_v4(),
                role: ChatRole::User,
                content: "What is the goal?".to_string(),
                question_type: Some("goal".to_string()),
                answer: None,
                created_at_ms: 1234567890000,
            };

            let serialized = serde_json::to_string(&message).unwrap();
            let deserialized: PlanningMessage = serde_json::from_str(&serialized).unwrap();

            assert_eq!(message.question_type, deserialized.question_type);
            assert_eq!(message.question_type, Some("goal".to_string()));
        }

        #[test]
        fn test_planning_message_with_answer() {
            let message = PlanningMessage {
                id: Uuid::new_v4(),
                role: ChatRole::User,
                content: "What is the goal?".to_string(),
                question_type: Some("goal".to_string()),
                answer: Some("To build a great product".to_string()),
                created_at_ms: 1234567890000,
            };

            let serialized = serde_json::to_string(&message).unwrap();
            let deserialized: PlanningMessage = serde_json::from_str(&serialized).unwrap();

            assert_eq!(message.answer, deserialized.answer);
            assert_eq!(message.answer, Some("To build a great product".to_string()));
        }

        #[test]
        fn test_send_planning_message_request() {
            let request = SendPlanningMessageRequest {
                content: "What is the timeline?".to_string(),
                question_type: Some("timeline".to_string()),
                answer: None,
            };

            let serialized = serde_json::to_string(&request).unwrap();
            let deserialized: SendPlanningMessageRequest = serde_json::from_str(&serialized).unwrap();

            assert_eq!(request.content, deserialized.content);
            assert_eq!(request.question_type, deserialized.question_type);
        }

        #[test]
        fn test_generate_prd_request() {
            let request = GeneratePRDRequest {
                project_id: create_test_project_id(),
                include_tasks: false,
            };

            let serialized = serde_json::to_string(&request).unwrap();
            let deserialized: GeneratePRDRequest = serde_json::from_str(&serialized).unwrap();

            assert_eq!(request.project_id, deserialized.project_id);
            assert_eq!(request.include_tasks, deserialized.include_tasks);
        }

        #[test]
        fn test_set_planning_state_request() {
            let request = SetPlanningStateRequest {
                state: PlanningState::Breakdown,
            };

            let serialized = serde_json::to_string(&request).unwrap();
            let deserialized: SetPlanningStateRequest = serde_json::from_str(&serialized).unwrap();

            assert_eq!(request.state, deserialized.state);
        }
    }

    mod time_tracking_tests {
        use super::*;

        #[test]
        fn test_task_time_tracking() {
            let task = Task {
                estimated_hours: Some(8.0),
                actual_hours: Some(6.5),
                ..create_test_task()
            };

            assert_eq!(task.estimated_hours, Some(8.0));
            assert_eq!(task.actual_hours, Some(6.5));
        }

        #[test]
        fn test_task_without_time_tracking() {
            let task = Task {
                estimated_hours: None,
                actual_hours: None,
                ..create_test_task()
            };

            assert!(task.estimated_hours.is_none());
            assert!(task.actual_hours.is_none());
        }

        #[test]
        fn test_user_story_points() {
            let user_story = UserStory {
                story_points: Some(5),
                ..create_test_user_story()
            };

            assert_eq!(user_story.story_points, Some(5));
        }

        #[test]
        fn test_user_story_without_points() {
            let user_story = UserStory {
                story_points: None,
                ..create_test_user_story()
            };

            assert!(user_story.story_points.is_none());
        }

        #[test]
        fn test_timestamps() {
            let task = create_test_task();
            assert!(task.created_at_ms > 0);
            assert!(task.updated_at_ms > 0);
        }
    }
}
