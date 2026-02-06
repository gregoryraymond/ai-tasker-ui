## 1. Architecture Design

```mermaid
graph TD
  A[User Browser/Desktop] --> B[Dioxus WebAssembly App]
  B --> C[Supabase SDK]
  C --> D[Supabase Auth]
  C --> E[Supabase Database]
  C --> F[Supabase Storage]
  B --> G[AI Service API]
  
  H[Tauri Wrapper] --> B
  
  subgraph "Frontend Layer (WebAssembly)"
      B
  end

  subgraph "Service Layer (Provided by Supabase)"
      D
      E
      F
  end

  subgraph "External Services"
      G
  end

  subgraph "Optional Desktop Layer"
      H
  end
```

## 2. Technology Description
- **Frontend**: Dioxus (Rust-based UI framework) compiled to WebAssembly + tailwindcss@3
- **Language**: Rust compiled to WebAssembly for browser execution
- **State Management**: Dioxus signals + Rust state management
- **UI Components**: Dioxus components + Tailwind CSS (mobile-first responsive)
- **Icons**: Lucide (cross-platform icon library)
- **AI Integration**: OpenAI API / Claude API (direct from WASM frontend)
- **Build Tool**: Dioxus CLI + WASM toolchain
- **Optional Desktop**: Tauri v2 wrapper for native desktop experience

## 3. Route/Component Structure
| Component | Purpose |
|-----------|---------|
| DashboardView | Main dashboard showing all projects and task statistics |
| ProjectListView | Project listing with search and filtering capabilities |
| ProjectDetailView | Individual project view with task hierarchy |
| TaskDetailView | Task detail page with chat and sub-task management |
| SettingsView | User preferences and configuration interface |
| AuthView | Authentication interface for user login/registration |

## 3.1 Responsive Design Features
- **Mobile-First**: Touch-optimized interactions and mobile breakpoints
- **Responsive Layout**: Adaptive grid and navigation for all screen sizes
- **Touch Gestures**: Swipe actions for task management on mobile
- **Progressive Web App**: Installable on mobile devices

## 3.2 Desktop Features (Tauri Wrapper)
- **System Tray**: Quick access to active tasks and notifications (when wrapped in Tauri)
- **Global Shortcuts**: Keyboard shortcuts for common actions (desktop only)
- **Native Menus**: Platform-specific menu bar integration (desktop only)
- **Window Management**: Multiple windows for different projects/tasks (desktop only)

## 4. WebAssembly Integration

### 4.1 WASM Compilation
The Dioxus application is compiled to WebAssembly for maximum performance and cross-platform compatibility. This enables:
- **Universal Deployment**: Single codebase runs in browsers and desktop wrappers
- **Native Performance**: Rust compiled to WASM provides near-native execution speed
- **Small Bundle Size**: Efficient WASM binaries for fast loading
- **Security**: Sandboxed execution environment in browsers

### 4.2 Browser APIs
Direct access to browser APIs from Rust/WASM:
- **Local Storage**: Client-side data persistence
- **Service Workers**: Background sync and offline support
- **Web APIs**: Fetch, WebSocket, File API access

## 5. API Definitions

### 5.1 Authentication APIs

**User Login**
```
POST /api/auth/login
```

Request:
| Param Name | Param Type | isRequired | Description |
|------------|------------|------------|-------------|
| email | string | true | User email address |
| password | string | true | User password |

Response:
| Param Name | Param Type | Description |
|------------|------------|-------------|
| token | string | JWT authentication token |
| user | object | User profile information |

### 5.2 Task Management APIs

**Create Task**
```
POST /api/tasks
```

Request:
| Param Name | Param Type | isRequired | Description |
|------------|------------|------------|-------------|
| title | string | true | Task title |
| description | string | false | Task description |
| project_id | uuid | true | Parent project ID |
| parent_id | uuid | false | Parent task ID (for sub-tasks) |
| status | string | true | Task status (pending/in_progress/done) |
| execution_config | object | false | Docker container configuration |

Response:
| Param Name | Param Type | Description |
|------------|------------|-------------|
| id | uuid | Task unique identifier |
| status | string | Task status |
| created_at | timestamp | Creation timestamp |

### 5.3 Container Execution APIs

**Execute Task**
```
POST /api/tasks/{task_id}/execute
```

Request:
| Param Name | Param Type | isRequired | Description |
|------------|------------|------------|-------------|
| container_image | string | true | Docker image to use |
| environment_vars | object | false | Environment variables for container |
| resource_limits | object | false | CPU/memory limits |

Response:
| Param Name | Param Type | Description |
|------------|------------|-------------|
| container_id | string | Docker container identifier |
| status | string | Execution status (starting/running/completed/failed) |
| logs_url | string | WebSocket URL for log streaming |

**Get Container Status**
```
GET /api/containers/{container_id}/status
```

Response:
| Param Name | Param Type | Description |
|------------|------------|-------------|
| status | string | Container status |
| resource_usage | object | CPU and memory usage |
| exit_code | integer | Container exit code (if completed) |

### 5.4 AI Chat APIs

**Send Message**
```
POST /api/chat/message
```

Request:
| Param Name | Param Type | isRequired | Description |
|------------|------------|------------|-------------|
| task_id | uuid | true | Task context ID |
| message | string | true | User message content |
| context | array | false | Previous conversation context |

Response:
| Param Name | Param Type | Description |
|------------|------------|-------------|
| response | string | AI generated response |
| context_id | uuid | Context identifier for conversation continuity |

## 6. Server Architecture

### 6.1 Backend Server Architecture
```rust
// Axum route handler example
async fn execute_task(
    Extension(state): Extension<AppState>,
    Json(payload): Json<ExecuteTaskRequest>
) -> Result<Json<ExecuteTaskResponse>, AppError> {
    // Create Docker container
    // Stream logs to client
    // Update task status
}
```

### 6.2 Docker Runner Service
```rust
// Docker container management
async fn spawn_container(
    image: String,
    env_vars: HashMap<String, String>,
    resource_limits: ResourceLimits
) -> Result<Container, DockerError> {
    // Use bollard to create container
    // Set resource constraints
    // Start container execution
}
```

### 6.3 Desktop-Only Features (Tauri)
- **App State**: Shared state between frontend and backend
- **Server Connection**: Remote server API client
- **AI Service**: External API calls handled by remote server
- **Local Cache**: Offline task and project caching

## 6. Data Model

### 6.1 Data Model Definition
```mermaid
erDiagram
  USER ||--o{ PROJECT : creates
  PROJECT ||--o{ TASK : contains
  TASK ||--o{ SUB_TASK : has
  TASK ||--o{ CHAT_MESSAGE : contains
  TASK ||--o{ EXECUTION : triggers
  EXECUTION ||--o{ CONTAINER : spawns
  USER ||--o{ API_KEY : manages
  
  USER {
      uuid id PK
      string email
      string password_hash
      string name
      string role
      timestamp created_at
      timestamp updated_at
  }
  PROJECT {
      uuid id PK
      uuid user_id FK
      string name
      string description
      string status
      timestamp created_at
      timestamp updated_at
  }
  TASK {
      uuid id PK
      uuid project_id FK
      uuid parent_id FK
      string title
      string description
      string status
      integer priority
      json execution_config
      timestamp created_at
      timestamp updated_at
  }
  CHAT_MESSAGE {
      uuid id PK
      uuid task_id FK
      string role
      string content
      timestamp created_at
  }
  EXECUTION {
      uuid id PK
      uuid task_id FK
      uuid container_id FK
      string status
      json result
      integer exit_code
      timestamp started_at
      timestamp completed_at
  }
  CONTAINER {
      uuid id PK
      string container_id
      string image
      json resource_usage
      string status
      timestamp created_at
      timestamp updated_at
  }
  API_KEY {
      uuid id PK
      uuid user_id FK
      string name
      string key_hash
      json permissions
      timestamp created_at
      timestamp last_used
  }
```

### 6.2 Data Definition Language

**Users Table**
```sql
-- create table
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    name VARCHAR(100) NOT NULL,
    role VARCHAR(20) DEFAULT 'user' CHECK (role IN ('user', 'admin')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- create indexes
CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_role ON users(role);
```

**Projects Table**
```sql
-- create table
CREATE TABLE projects (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    status VARCHAR(20) DEFAULT 'active' CHECK (status IN ('active', 'completed', 'archived')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- create indexes
CREATE INDEX idx_projects_user_id ON projects(user_id);
CREATE INDEX idx_projects_status ON projects(status);
```

**Tasks Table**
```sql
-- create table
CREATE TABLE tasks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID REFERENCES projects(id) ON DELETE CASCADE,
    parent_id UUID REFERENCES tasks(id) ON DELETE CASCADE,
    title VARCHAR(255) NOT NULL,
    description TEXT,
    status VARCHAR(20) DEFAULT 'pending' CHECK (status IN ('pending', 'in_progress', 'done')),
    priority INTEGER DEFAULT 1 CHECK (priority >= 1 AND priority <= 5),
    execution_config JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- create indexes
CREATE INDEX idx_tasks_project_id ON tasks(project_id);
CREATE INDEX idx_tasks_parent_id ON tasks(parent_id);
CREATE INDEX idx_tasks_status ON tasks(status);
```

**Executions Table**
```sql
-- create table
CREATE TABLE executions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    task_id UUID REFERENCES tasks(id) ON DELETE CASCADE,
    container_id UUID REFERENCES containers(id),
    status VARCHAR(20) DEFAULT 'pending' CHECK (status IN ('pending', 'running', 'completed', 'failed')),
    result JSONB,
    exit_code INTEGER,
    started_at TIMESTAMP WITH TIME ZONE,
    completed_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- create indexes
CREATE INDEX idx_executions_task_id ON executions(task_id);
CREATE INDEX idx_executions_status ON executions(status);
CREATE INDEX idx_executions_created_at ON executions(created_at DESC);
```

**Containers Table**
```sql
-- create table
CREATE TABLE containers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    container_id VARCHAR(128) UNIQUE NOT NULL,
    image VARCHAR(255) NOT NULL,
    resource_usage JSONB,
    status VARCHAR(20) DEFAULT 'creating' CHECK (status IN ('creating', 'running', 'stopped', 'removed')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- create indexes
CREATE INDEX idx_containers_container_id ON containers(container_id);
CREATE INDEX idx_containers_status ON containers(status);
```

**API Keys Table**
```sql
-- create table
CREATE TABLE api_keys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    key_hash VARCHAR(255) NOT NULL,
    permissions JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    last_used TIMESTAMP WITH TIME ZONE
);

-- create indexes
CREATE INDEX idx_api_keys_user_id ON api_keys(user_id);
CREATE INDEX idx_api_keys_key_hash ON api_keys(key_hash);
```

## 8. Security & Performance

### 8.1 Web Security
- **HTTPS Enforcement**: All API calls over secure connections
- **JWT Authentication**: Token-based authentication for API access
- **CORS Configuration**: Proper cross-origin resource sharing setup
- **Input Validation**: Client-side validation with server verification
- **XSS Protection**: Built-in protections in Dioxus framework
- **Docker Security**: Container isolation and resource limits

### 8.2 Performance Optimization
- **WASM Performance**: Rust compiled to WASM for optimal execution
- **Local Caching**: Browser storage for offline access and speed
- **Lazy Loading**: Components loaded on-demand for faster initial load
- **Virtual DOM**: Efficient Dioxus virtual DOM for minimal re-renders
- **Bundle Optimization**: Tree-shaking and code splitting for smaller bundles
- **Database Optimization**: Connection pooling and query optimization
- **Container Resource Management**: CPU/memory limits and cleanup policies

### 8.3 Server Security
- **Authentication**: JWT tokens with refresh mechanism
- **Authorization**: Role-based access control (user/admin)
- **API Rate Limiting**: Prevent abuse and resource exhaustion
- **Docker Isolation**: Secure container execution environment
- **Network Security**: Internal communication over secure channels
- **Secrets Management**: Secure storage of API keys and credentials

### 8.4 Container Management
- **Resource Limits**: CPU, memory, and disk constraints per container
- **Image Management**: Secure container image registry and scanning
- **Log Management**: Centralized logging with retention policies
- **Cleanup Policies**: Automatic removal of completed containers
- **Health Monitoring**: Container health checks and restart policies
- **Multi-tenancy**: Isolation between different user executions