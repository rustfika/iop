# iop · Design

## 1. 产品定位

**对标**：iotop（Guillaume Chazarain 2007 起的 Python 工具）。
**痛点**：
- Python 启动慢（~200ms，对监控工具是劣势）
- 依赖 taskstats，需 root
- 容器视角缺失（看不到 cgroup 归属）
- 无 JSON 输出
- 无 K8s 感知

**`iop` 的差异化**：
1. eBPF block tracepoints —— 不需要 root（CAP_BPF 即可）
2. 单静态二进制 —— 容器镜像友好（无 Python 运行时）
3. cgroup v2 → K8s Pod 自动归属（**杀手锏**）
4. JSON / NDJSON 输出
5. 10ms 启动

## 2. 数据源

```text
[block_rq_issue]   ──►  IN_FLIGHT[req_ptr] = (issue_ts, pid, comm, cgroup_id)
[block_rq_complete] ──►  匹配 req_ptr，emit IoEvent { latency, bytes, ... }
```

来自 `obs-io-ebpf` crate（住在 obs 仓库）。`iop` 在用户态加载这个 eBPF 程序、attach、消费 ring buffer。

## 3. CLI

| flag | 作用 |
|---|---|
| `--interval <MS>` | 刷新间隔（默认 1000ms） |
| `--only-active` | 只显示有 IO 的进程 |
| `--group-by <KIND>` | none/cgroup/container/pod |
| `--sort <COL>` | bytes/iops/latency/pid |
| `-o, --output <FMT>` | tui (默认) / ndjson / summary |
| `--duration <S>` | 跑 N 秒后退出（batch 模式） |
| `--device <NAME>` | 只看某个块设备（如 `nvme0n1`） |

## 4. TUI

```
┌────────────────────────────────────────────────────────────────┐
│ iop  ↻ 1s   total: 245 MB/s read, 89 MB/s write   procs: 1238  │
├────────────────────────────────────────────────────────────────┤
│ PID   COMM         CGROUP / POD              READ      WRITE    │
│ 4521  postgres     k8s/db-pod-a3b...         180 MB/s  45 MB/s ▮│
│ 3201  redis-server k8s/cache-pod-...          25 MB/s  10 MB/s ▮│
│ 8910  kworker/u8:3 system/-                   18 MB/s  20 MB/s  │
│ ...                                                             │
├────────────────────────────────────────────────────────────────┤
│ Selected: postgres (PID 4521)                                  │
│  cgroup: /sys/fs/cgroup/kubepods.slice/.../crio-XXX.scope      │
│  device: nvme0n1                                                │
│  ops/s:  read 18,000  write 4,500                              │
│  latency p50/p99: 200μs / 4.5ms                                 │
│  sparkline: ▁▂▄█▆▃▂▁▁▂▃▅▇█▇▅▄                                  │
├────────────────────────────────────────────────────────────────┤
│ [q] quit [j/k] nav [g] group [s] sort [/] filter [?] help     │
└────────────────────────────────────────────────────────────────┘
```

复用 `obs-tui::ProcessListWidget` + `Sparkline`。

## 5. Pod / Container 归属

cgroup v2 path 解析（参考 obs-proc DESIGN）：
- K8s containerd: `/kubepods.slice/kubepods-{podqos}.slice/kubepods-{podqos}-pod{uid}.slice/cri-containerd-{cid}.scope`
- K8s CRI-O: `/kubepods.slice/.../crio-{cid}.scope`
- Docker: `/system.slice/docker-{cid}.scope`

`--group-by pod` 时按 `pod_uid` 聚合；显示 pod uid → 后期可调 Kubernetes API 反查 namespace/pod-name（需 RBAC）。

P3 v0.1：只显示 cgroup path / container id。P3.5 加 K8s API 反查作为可选 feature。

## 6. 输出格式

### tui（默认）：上面那张图

### ndjson

每个 IoEvent 一行：
```json
{"ts":"2026-05-28T10:11:12Z","pid":4521,"comm":"postgres","cgroup":"/kubepods.slice/...","op":"read","bytes":4096,"latency_us":200,"device":"nvme0n1"}
```

适合喂 Prometheus / Vector / Datadog。

### summary

每个 interval 一段：
```
=== 2026-05-28T10:11:12Z (last 1s) ===
TOTAL: 245 MB/s read, 89 MB/s write

TOP 10:
  4521 postgres        180 MB/s read    45 MB/s write
  3201 redis-server     25 MB/s read    10 MB/s write
  ...
```

适合 cron job + 日志归档。

## 7. 性能预算

- 在 100k IOPS 的负载下：丢事件率 < 0.1%
- iop 进程自身 CPU：< 5% (单 core)
- 内存：< 100 MB（含 1 万进程缓存）

## 8. 测试

- mock /proc + mock eBPF events
- e2e：`dd if=/dev/zero of=/tmp/x bs=1M count=1000` 同时跑 `iop --duration 5 -o ndjson`，统计字节数匹配 dd
- fio 标准负载：验证 latency 分布合理
- 多 cgroup 场景：在 systemd-run 起两个有不同 cgroup 的 dd，验证 iop 分组正确

## 9. 风险

- **`block_rq_issue` 的 PID 可能不是真发起方**（writeback 由 kworker 完成）。P3 v0.1 接受这个限制；README 写明，未来可选追溯 inode → 文件 → 进程链。
- **老内核（5.8 以下）不支持 CAP_BPF**：依然需要 root；README 写明。
- **eBPF 程序大小限制**：尽量精简，避免 verifier 拒绝。

## 10. 不在范围内

- ❌ network IO（用 `bandwhich` / `td`）
- ❌ filesystem 层（用 `bpftrace` / `bcc-tools/filetop`）
- ❌ 业务层 SQL 统计（不是磁盘工具该做的）
