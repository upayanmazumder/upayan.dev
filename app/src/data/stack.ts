import type { StackGroup } from './types';

/**
 * `icon` is a key in `brands` (a simple-icons export name or a custom key).
 * Items come from the languages, package manifests, and infrastructure files in my GitHub repositories.
 */
export const stack: StackGroup[] = [
  {
    label: 'Languages',
    items: [
      { name: 'TypeScript', icon: 'siTypescript' },
      { name: 'Go', icon: 'siGo' },
      { name: 'Rust', icon: 'siRust' },
      { name: 'Python', icon: 'siPython' },
      { name: 'SQL', icon: 'siPostgresql' },
    ],
  },
  {
    label: 'Frameworks',
    items: [
      { name: 'React', icon: 'siReact' },
      { name: 'Next.js', icon: 'siNextdotjs' },
      { name: 'Node.js', icon: 'siNodedotjs' },
      { name: 'Tailwind CSS', icon: 'siTailwindcss' },
      { name: 'GSAP', icon: 'siGsap' },
      { name: 'Express', icon: 'siExpress' },
      { name: 'FastAPI', icon: 'siFastapi' },
      { name: 'Flask', icon: 'siFlask' },
      { name: 'axum' },
      { name: 'Tokio', icon: 'siTokio' },
      { name: 'Vue', icon: 'siVuedotjs' },
      { name: 'Astro', icon: 'siAstro' },
      { name: 'TanStack Query', icon: 'siTanstack' },
    ],
  },
  {
    label: 'AI & LLM',
    items: [
      { name: 'LiteLLM' },
      { name: 'LangGraph', icon: 'siLanggraph' },
      { name: 'LangChain', icon: 'siLangchain' },
      { name: 'MCP', icon: 'siModelcontextprotocol' },
      { name: 'LiveKit', icon: 'siLivekit' },
      { name: 'Chroma' },
      { name: 'SearXNG', icon: 'siSearxng' },
    ],
  },
  {
    label: 'APIs & Media',
    items: [
      { name: 'gRPC' },
      { name: 'OpenAPI', icon: 'siOpenapiinitiative' },
      { name: 'FFmpeg', icon: 'siFfmpeg' },
      { name: 'Ghost', icon: 'siGhost' },
      { name: 'Razorpay', icon: 'siRazorpay' },
      { name: 'YouTube Data API', icon: 'siYoutube' },
    ],
  },
  {
    label: 'Data',
    items: [
      { name: 'PostgreSQL', icon: 'siPostgresql' },
      { name: 'MongoDB', icon: 'siMongodb' },
      { name: 'Redis', icon: 'siRedis' },
      { name: 'SQLite', icon: 'siSqlite' },
      { name: 'MinIO', icon: 'siMinio' },
      { name: 'Firebase', icon: 'siFirebase' },
      { name: 'SQLAlchemy', icon: 'siSqlalchemy' },
      { name: 'Drizzle', icon: 'siDrizzle' },
    ],
  },
  {
    label: 'Infrastructure',
    items: [
      { name: 'Git', icon: 'siGit' },
      { name: 'Docker', icon: 'siDocker' },
      { name: 'Kubernetes', icon: 'siKubernetes' },
      { name: 'KEDA', icon: 'keda' },
      { name: 'Argo CD', icon: 'siArgo' },
      { name: 'Kustomize' },
      { name: 'Helm', icon: 'siHelm' },
      { name: 'Traefik', icon: 'siTraefikproxy' },
      { name: 'Terraform', icon: 'siTerraform' },
      { name: 'Ansible', icon: 'siAnsible' },
      { name: 'GitHub Actions', icon: 'siGithubactions' },
      { name: 'Cloudflare', icon: 'siCloudflare' },
      { name: 'Linux', icon: 'siLinux' },
    ],
  },
  {
    label: 'Observability & Security',
    items: [
      { name: 'Prometheus', icon: 'siPrometheus' },
      { name: 'Grafana', icon: 'siGrafana' },
      { name: 'Loki', icon: 'loki' },
      { name: 'OpenTelemetry', icon: 'siOpentelemetry' },
      { name: 'SOPS', icon: 'sops' },
      { name: 'Restic', icon: 'restic' },
    ],
  },
  {
    label: 'Testing',
    items: [
      { name: 'pytest', icon: 'siPytest' },
      { name: 'Vitest', icon: 'siVitest' },
      { name: 'Playwright' },
    ],
  },
];
