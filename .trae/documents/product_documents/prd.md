## 1. Product Overview
AI Tasker UI is a remote-controlled task management system that transforms AI-assisted coding from linear chat interactions into structured, project-based workflows with server-side execution capabilities. Unlike traditional chat interfaces, it organizes work around tasks and projects while executing code generation and automation through Docker containers on a remote server.

The product targets developers, project managers, and teams who need structured AI assistance with actual code execution for complex coding projects. Built with Rust (Dioxus) frontend and Rust (Axum) backend, it provides a modern alternative to scattered chat-based interactions with real task execution capabilities on remote infrastructure.

## 2. Core Features

### 2.1 User Roles
| Role | Registration Method | Core Permissions |
|------|---------------------|------------------|
| User | Email registration | Create tasks, manage projects, use AI chat, execute containers |
| Guest | Limited access without registration | View public tasks, limited AI interactions |
| Admin | Manual setup | Full system access, manage users, monitor runners |

### 2.2 Feature Module
Our AI Tasker UI consists of the following main pages:
1. **Dashboard**: Project overview, task statistics, recent activities, runner status.
2. **Project View**: Task hierarchy, project progress, team collaboration, execution logs.
3. **Task Detail**: Task-specific chat, sub-task management, status tracking, code execution.
4. **Settings**: User preferences, API keys, project configurations, runner management.
5. **Runner Control**: Monitor Docker containers, execution status, resource usage.

### 2.3 Page Details
| Page Name | Module Name | Feature description |
|-----------|-------------|---------------------|
| Dashboard | Project Overview | Display all active projects with progress indicators and quick stats. |
| Dashboard | Task Statistics | Show task completion rates, pending items, and time tracking. |
| Dashboard | Recent Activities | List recent task updates, AI interactions, and team activities. |
| Dashboard | Runner Status | Display active Docker containers, resource usage, and execution queue. |
| Project View | Task Hierarchy | Visualize parent tasks and sub-tasks in expandable tree structure. |
| Project View | Project Progress | Show overall project completion percentage and milestone tracking. |
| Project View | Team Collaboration | Display team member avatars and current task assignments. |
| Task Detail | Task-Specific Chat | Maintain contextual AI conversations tied to specific tasks. |
| Task Detail | Sub-task Management | Create, edit, and reorder sub-tasks with drag-and-drop. |
| Task Detail | Status Tracking | Update task status (Pending, In Progress, Done) with visual indicators. |
| Task Detail | Code Execution | Trigger Docker containers to execute code generation or automation tasks. |
| Task Detail | Execution Logs | View real-time logs from running containers and execution results. |
| Settings | User Preferences | Configure theme, notifications, and default settings. |
| Settings | API Keys | Manage AI service API keys securely. |
| Settings | Project Configurations | Set project templates and default task structures. |
| Settings | Runner Management | Configure Docker settings, resource limits, and container templates. |
| Runner Control | Container Monitor | Real-time view of running containers, status, and resource consumption. |
| Runner Control | Execution Queue | Manage pending tasks and execution priority. |
| Runner Control | Resource Usage | Monitor CPU, memory, and disk usage across all containers. |

## 3. Core Process
**User Flow**: Users connect to a remote server, create projects with high-level goals, then break them down into executable tasks. Each task maintains its own AI chat context and can trigger Docker containers for code execution. Users monitor execution progress, view logs, and track task completion through the remote runner system.

**Remote Execution Flow**: When a task requires code execution, the backend spawns a Docker container with the appropriate environment. The container runs the task, streams logs back to the user, and reports completion status. Multiple containers can run concurrently with resource isolation.

```mermaid
graph TD
  A[Dashboard] --> B[Create Project]
  B --> C[Project View]
  C --> D[Create Task]
  D --> E[Task Detail]
  E --> F[AI Chat Interaction]
  E --> G[Create Sub-task]
  E --> H[Execute Task]
  H --> I[Docker Container]
  I --> J[Execution Logs]
  J --> E
  G --> E
  F --> K[Update Task Status]
  K --> C
  A --> L[Runner Control]
  L --> M[Container Monitor]
  L --> N[Resource Usage]
```

## 4. User Interface Design

### 4.1 Design Style
- **Primary Colors**: Deep blue (#1E40AF) for primary actions, slate gray (#64748B) for secondary elements
- **Button Style**: Rounded corners (8px radius), subtle shadows, hover effects
- **Font**: Inter for UI elements, JetBrains Mono for code blocks
- **Layout Style**: Card-based layout with generous whitespace, top navigation bar
- **Icons**: Minimal line icons from Lucide React library

### 4.2 Page Design Overview
| Page Name | Module Name | UI Elements |
|-----------|-------------|-------------|
| Dashboard | Project Overview | Grid of project cards with progress bars, status badges, and last modified timestamps. |
| Dashboard | Task Statistics | Circular progress indicators, number counters with animation, trend arrows. |
| Project View | Task Hierarchy | Collapsible tree structure with indentation, drag handles, status color coding. |
| Task Detail | Task-Specific Chat | Split-pane layout with chat on right, task details on left, resizable panels. |
| Task Detail | Sub-task Management | Inline editing, checkbox completion, priority indicators, due date badges. |

### 4.3 Platform & Responsiveness
Mobile-first responsive web application that adapts seamlessly to desktop, tablet, and mobile devices. Primary distribution as a web app accessible via URL, with optional Tauri wrapper for native desktop experience. Touch-optimized interactions with responsive breakpoints for optimal user experience across all screen sizes.

### 4.4 3D Scene Guidance
Not applicable - this is a 2D web application focused on productivity and task management.