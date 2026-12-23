//! macOS 명령 출력 파서. 입력은 명령의 표준 출력 텍스트뿐이다.

use std::collections::HashMap;

use crate::snapshot::Listener;

/// `ps -ww -axo pid=,ppid=,pgid=,uid=,tty=,user=,lstart=,command=`의 한 줄.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessRow {
    pub pid: u32,
    pub ppid: u32,
    pub pgid: u32,
    pub uid: u32,
    /// 터미널 이름. 터미널이 없으면 `??`. ps의 `tdev`(`16/1`)는 `ttys001`로 바꿔 둔다.
    pub tty: String,
    pub user: String,
    /// `lstart` 다섯 칸을 공백 하나로 이은 값(예: "Wed Nov 18 09:00:00 2026").
    pub started_at: String,
    pub command: String,
}

/// launchd 서비스 목록의 실행 중인 항목 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchdJob {
    pub pid: u32,
    pub label: String,
}

/// `launchctl print <도메인>/<라벨>`에서 쓰는 값.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServiceDetail {
    pub path: Option<String>,
    pub program: Option<String>,
    pub arguments: Vec<String>,
    pub working_directory: Option<String>,
    pub state: Option<String>,
    pub pid: Option<u32>,
}

impl ServiceDetail {
    /// 실행 파일 경로. `program`이 없으면 첫 인수.
    pub fn executable(&self) -> Option<&str> {
        self.program
            .as_deref()
            .or_else(|| self.arguments.first().map(String::as_str))
    }
}

/// 헤더의 열 이름 목록. `Local Address`처럼 두 단어인 이름은 하나로 합친다.
fn netstat_columns(header: &str) -> Vec<String> {
    let mut columns: Vec<String> = Vec::new();
    for token in header.split_whitespace() {
        let merge = token == "Address"
            && matches!(
                columns.last().map(String::as_str),
                Some("Local" | "Foreign")
            );
        match columns.last_mut() {
            Some(last) if merge => {
                last.push(' ');
                last.push_str(token);
            }
            _ => columns.push(token.to_owned()),
        }
    }
    columns
}

/// PID가 든 netstat 열(docs/DESIGN.md "netstat 읽기", DC-23).
#[derive(Debug, Clone, Copy)]
enum PidColumn {
    /// macOS 15: 숫자만 든 `pid` 열.
    Pid(usize),
    /// macOS 26: `<이름>:<PID>`가 든 `process:pid` 열. 이름에 공백이 들어갈 수 있다.
    Process(usize),
}

impl PidColumn {
    fn index(self) -> usize {
        match self {
            PidColumn::Pid(index) | PidColumn::Process(index) => index,
        }
    }

    fn parse(self, cell: &str) -> Option<u32> {
        match self {
            PidColumn::Pid(_) => cell.parse().ok(),
            PidColumn::Process(_) => cell.rsplit_once(':')?.1.parse().ok(),
        }
    }
}

/// 한 행을 공백으로 나눠 헤더 열 순서에 맞춘다.
///
/// macOS 26의 프로세스 칸은 이름의 공백 때문에 여러 조각이 된다. 조각이 헤더 열 수보다 많으면 그만큼 프로세스 칸의
/// 앞 조각을 버려서, 그 칸에는 `:<PID>`로 끝나는 마지막 조각만 남기고 뒤 열은 오른쪽부터 맞춘다.
fn netstat_cells(line: &str, column_count: usize, pid: PidColumn) -> Vec<&str> {
    let mut cells: Vec<&str> = line.split_whitespace().collect();
    if let PidColumn::Process(index) = pid {
        let extra = cells.len().saturating_sub(column_count);
        if extra > 0 && index + extra < cells.len() {
            cells.drain(index..index + extra);
        }
    }
    cells
}

/// `netstat -anv -p tcp`에서 LISTEN 행을 읽는다.
///
/// PID 열은 macOS 15의 `pid`와 macOS 26의 `process:pid`를 모두 읽는다.
/// 같은 PID·포트·주소의 행(예: tcp4와 tcp6)은 하나로 합치고 `family`를 쉼표로 잇는다.
pub fn netstat_listeners(text: &str) -> Result<Vec<Listener>, String> {
    let mut lines = text.lines();
    let header = lines
        .by_ref()
        .find(|line| line.trim_start().starts_with("Proto"))
        .ok_or("netstat 출력에서 헤더를 찾지 못했습니다.")?;
    let columns = netstat_columns(header);
    let position = |name: &str| columns.iter().position(|column| column == name);
    let find = |name: &str| position(name).ok_or(format!("netstat 헤더에 `{name}` 열이 없습니다."));
    let proto_index = find("Proto")?;
    let local_index = find("Local Address")?;
    let state_index = find("(state)")?;
    let pid_column = position("pid")
        .map(PidColumn::Pid)
        .or_else(|| position("process:pid").map(PidColumn::Process))
        .ok_or("netstat 헤더에 `pid`나 `process:pid` 열이 없습니다.")?;

    let mut listeners: Vec<Listener> = Vec::new();
    for line in lines {
        let cells = netstat_cells(line, columns.len(), pid_column);
        let (Some(proto), Some(local), Some(state), Some(pid)) = (
            cells.get(proto_index),
            cells.get(local_index),
            cells.get(state_index),
            cells.get(pid_column.index()),
        ) else {
            continue;
        };
        if !proto.starts_with("tcp") || *state != "LISTEN" {
            continue;
        }
        let Some((address, port)) = local.rsplit_once('.') else {
            continue;
        };
        let (Ok(port), Some(pid)) = (port.parse::<u16>(), pid_column.parse(pid)) else {
            continue;
        };

        add_listener(&mut listeners, pid, address, port, proto);
    }
    Ok(listeners)
}

fn add_listener(listeners: &mut Vec<Listener>, pid: u32, address: &str, port: u16, proto: &str) {
    if let Some(existing) = listeners
        .iter_mut()
        .find(|l| l.pid == pid && l.port == port && l.address == address)
    {
        if !existing.family.split(',').any(|family| family == proto) {
            existing.family.push(',');
            existing.family.push_str(proto);
        }
        return;
    }
    listeners.push(Listener {
        port,
        address: address.to_owned(),
        family: proto.to_owned(),
        pid,
    });
}

/// nettop -m tcp -n -L 1 -J state. 프로세스 이름은 PID 판별에 쓰지 않는다.
pub fn nettop_listeners(text: &str) -> Result<Vec<Listener>, String> {
    let mut lines = text.lines();
    if lines.next() != Some(",state,") {
        return Err("nettop 출력에서 state 헤더를 찾지 못했습니다.".into());
    }
    let mut listeners = Vec::new();
    let mut pid = None;
    for line in lines {
        let Some((endpoint, state)) = line.strip_suffix(',').and_then(|row| row.rsplit_once(','))
        else {
            return Err("nettop 행을 읽지 못했습니다.".into());
        };
        // 상태가 빠진 연결 행의 마지막 숫자는 원격 포트일 수 있다.
        let socket_row = ["tcp4 ", "tcp6 ", "tcp46 "]
            .iter()
            .any(|prefix| endpoint.starts_with(prefix));
        if !socket_row && !endpoint.contains("<->") && state.is_empty() {
            pid = endpoint
                .rsplit_once('.')
                .filter(|(name, id)| !name.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|(_, id)| id.parse::<u32>().ok())
                .filter(|id| *id > 0);
            continue;
        }
        if state.is_empty() || !socket_row || !endpoint.contains("<->") {
            return Err("nettop 연결 행을 읽지 못했습니다.".into());
        }
        if state != "Listen" {
            continue;
        }
        let error = "nettop Listen 행의 PID나 주소를 읽지 못했습니다.";
        let pid = pid.ok_or(error)?;
        let (proto, pair) = endpoint.split_once(' ').ok_or(error)?;
        let (local, _) = pair.split_once("<->").ok_or(error)?;
        let (address, port) = local.rsplit_once(['.', ':']).ok_or(error)?;
        let port = port.parse::<u16>().ok().filter(|n| *n > 0).ok_or(error)?;
        if address != "*"
            && address
                .split('%')
                .next()
                .unwrap_or_default()
                .parse::<std::net::IpAddr>()
                .is_err()
        {
            return Err(error.into());
        }
        add_listener(&mut listeners, pid, address, port, proto);
    }
    Ok(listeners)
}

/// 공백으로 나뉜 앞 `count`개 칸과 나머지 원문을 돌려준다. 나머지의 안쪽 공백은 그대로 둔다.
fn split_fields(line: &str, count: usize) -> Option<(Vec<&str>, &str)> {
    let mut rest = line;
    let mut fields = Vec::with_capacity(count);
    for _ in 0..count {
        rest = rest.trim_start();
        let end = rest.find(char::is_whitespace)?;
        fields.push(&rest[..end]);
        rest = &rest[end..];
    }
    Some((fields, rest.trim()))
}

/// ps 출력을 읽는다. 형식이 맞지 않는 줄 수를 함께 돌려준다.
pub fn ps_rows(text: &str) -> (Vec<ProcessRow>, usize) {
    let mut rows = Vec::new();
    let mut skipped = 0;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        match ps_row(line) {
            Some(row) => rows.push(row),
            None => skipped += 1,
        }
    }
    (rows, skipped)
}

fn ps_row(line: &str) -> Option<ProcessRow> {
    // pid ppid pgid uid tty user, lstart 다섯 칸, 나머지는 명령줄.
    let (fields, command) = split_fields(line, 11)?;
    if command.is_empty() {
        return None;
    }
    Some(ProcessRow {
        pid: fields[0].parse().ok()?,
        ppid: fields[1].parse().ok()?,
        pgid: fields[2].parse().ok()?,
        // macOS의 nobody는 uid가 -2로 나온다. 커널 값(4294967294)과 같게 32비트로 감는다.
        uid: fields[3].parse::<i64>().ok()? as u32,
        tty: tty_name(fields[4]),
        user: fields[5].to_owned(),
        started_at: fields[6..11].join(" "),
        command: command.to_owned(),
    })
}

/// ps `tdev` 값(주/부 번호)을 터미널 이름으로. macOS의 가상 터미널 `ttysNNN`은 주 번호 16이다.
/// `tty` 열은 이름을 찾느라 프로세스가 많으면 수백 ms가 걸려서 `tdev`를 읽는다(docs/DESIGN.md "수집").
/// 이름(`ttys001`, `??`)이 오면 그대로 둔다.
fn tty_name(field: &str) -> String {
    match field.split_once('/') {
        Some(("16", minor)) if minor.parse::<u32>().is_ok() => format!("ttys{minor:0>3}"),
        _ => field.to_owned(),
    }
}

/// `launchctl print system` 또는 `gui/<uid>`의 `services = { … }` 안에서 실행 중인 항목을 읽는다.
pub fn launchctl_services(text: &str) -> Vec<LaunchdJob> {
    let mut jobs = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if !inside {
            inside = trimmed == "services = {";
            continue;
        }
        if trimmed == "}" {
            break;
        }
        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        if let [pid, _status, label] = tokens.as_slice() {
            if let Ok(pid) = pid.parse::<u32>() {
                if pid > 0 {
                    jobs.push(LaunchdJob {
                        pid,
                        label: (*label).to_owned(),
                    });
                }
            }
        }
    }
    jobs
}

/// `launchctl print <도메인>/<라벨>`의 맨 바깥 값들을 읽는다.
pub fn launchctl_detail(text: &str) -> ServiceDetail {
    let mut detail = ServiceDetail::default();
    let mut depth = 0usize;
    let mut in_arguments = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "}" {
            depth = depth.saturating_sub(1);
            in_arguments = false;
            continue;
        }
        if in_arguments && depth == 2 {
            detail.arguments.push(trimmed.to_owned());
            continue;
        }
        if let Some(key) = trimmed.strip_suffix(" = {") {
            depth += 1;
            in_arguments = depth == 2 && key == "arguments";
            continue;
        }
        if depth != 1 {
            continue;
        }
        let Some((key, value)) = trimmed.split_once(" = ") else {
            continue;
        };
        let value = value.trim().to_owned();
        match key {
            "path" => detail.path = Some(value),
            "program" => detail.program = Some(value),
            "working directory" => detail.working_directory = Some(value),
            "state" => detail.state = Some(value),
            "pid" => detail.pid = value.parse().ok(),
            _ => {}
        }
    }
    detail
}

/// `lsof -a -p <PID 목록> -d cwd -Fn`에서 PID별 작업 폴더를 읽는다.
pub fn lsof_cwd(text: &str) -> HashMap<u32, String> {
    let mut cwd = HashMap::new();
    let mut current: Option<u32> = None;
    for line in text.lines() {
        if let Some(pid) = line.strip_prefix('p') {
            current = pid.parse().ok();
        } else if let (Some(path), Some(pid)) = (line.strip_prefix('n'), current) {
            cwd.insert(pid, path.to_owned());
        }
    }
    cwd
}

/// `docker ps --no-trunc --format '{{json .}}'`의 컨테이너 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockerContainer {
    pub id: String,
    pub name: String,
    /// 호스트 쪽 tcp 포트(중복 없이 오름차순).
    pub host_ports: Vec<u16>,
}

/// `docker ps`의 JSON 줄들을 읽는다. 읽지 못한 줄 수를 함께 돌려준다.
pub fn docker_ps(text: &str) -> (Vec<DockerContainer>, usize) {
    let mut containers = Vec::new();
    let mut skipped = 0;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        match docker_row(line) {
            Some(container) => containers.push(container),
            None => skipped += 1,
        }
    }
    (containers, skipped)
}

fn docker_row(line: &str) -> Option<DockerContainer> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    let field = |name: &str| value.get(name).and_then(serde_json::Value::as_str);
    let id = field("ID")?.to_owned();
    // 여러 이름이 있으면 쉼표로 나뉜다. 첫 이름을 쓴다.
    let name = field("Names")?.split(',').next()?.trim().to_owned();
    if id.is_empty() || name.is_empty() {
        return None;
    }
    let mut host_ports: Vec<u16> = field("Ports")
        .unwrap_or("")
        .split(',')
        .flat_map(docker_host_ports)
        .collect();
    host_ports.sort_unstable();
    host_ports.dedup();
    Some(DockerContainer {
        id,
        name,
        host_ports,
    })
}

/// `0.0.0.0:5432->5432/tcp`, `[::]:8000-8001->8000-8001/tcp` 한 칸의 호스트 포트. 호스트 연결이 없거나 tcp가 아니면 없음.
fn docker_host_ports(mapping: &str) -> Vec<u16> {
    let Some((host, container)) = mapping.trim().split_once("->") else {
        return Vec::new();
    };
    if !container.ends_with("/tcp") {
        return Vec::new();
    }
    let Some((_, range)) = host.rsplit_once(':') else {
        return Vec::new();
    };
    let (start, end) = range.split_once('-').unwrap_or((range, range));
    match (start.parse::<u16>(), end.parse::<u16>()) {
        // 잘못된 범위가 수많은 포트로 펼쳐지지 않게 크기를 제한한다.
        (Ok(start), Ok(end)) if start <= end && end - start < 1024 => (start..=end).collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docker_ps_reads_ids_names_and_tcp_host_ports() {
        let text = concat!(
            r#"{"ID":"a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2","Names":"shop-db","Ports":"0.0.0.0:5432->5432/tcp, [::]:5432->5432/tcp"}"#,
            "\n",
            r#"{"ID":"b2c3d4e5f6a1","Names":"web,alias","Ports":"127.0.0.1:8000-8001->8000-8001/tcp, 0.0.0.0:5353->53/udp, 9000/tcp"}"#,
            "\n",
            r#"{"ID":"c3d4e5f6a1b2","Names":"quiet","Ports":""}"#,
            "\nnot json\n",
        );
        let (containers, skipped) = docker_ps(text);
        assert_eq!(skipped, 1);
        assert_eq!(containers.len(), 3);
        assert_eq!(containers[0].name, "shop-db");
        assert_eq!(containers[0].host_ports, [5432]);
        assert_eq!(containers[1].name, "web");
        assert_eq!(containers[1].host_ports, [8000, 8001]);
        assert!(containers[2].host_ports.is_empty());
    }

    #[test]
    fn docker_port_ranges_are_bounded() {
        assert_eq!(
            docker_host_ports("0.0.0.0:1-65535->1-65535/tcp"),
            Vec::<u16>::new()
        );
        assert_eq!(docker_host_ports("0.0.0.0:9-8->9-8/tcp"), Vec::<u16>::new());
        assert_eq!(docker_host_ports("garbage"), Vec::<u16>::new());
    }

    const NETSTAT: &str = "\
Active Internet connections (including servers)
Proto Recv-Q Send-Q  Local Address          Foreign Address        (state)          rxbytes      txbytes  rhiwat  shiwat    pid   epid state  options           gencnt    flags   flags1 usecnt rtncnt fltrs
tcp4       0      0  127.0.0.1.5173         127.0.0.1.50122        ESTABLISHED          512         2048  131072  131072   2102      0 00102 00000000 0000000000000a01 00000080 04000900      1      0 000001
tcp4       0      0  *.8080                 *.*                    LISTEN                 0            0  131072  131072   1101      0 00180 00000006 0000000000000b01 00000000 00000900      1      0 000000
tcp6       0      0  *.22                   *.*                    LISTEN                 0            0  131072  131072      1      0 00180 00000006 00000000000000ab 00000000 00000800      1      0 000000
tcp4       0      0  *.22                   *.*                    LISTEN                 0            0  131072  131072      1      0 00180 00000006 00000000000000ac 00000000 00000900      1      0 000000
tcp6       0      0  ::1.6379               *.*                    LISTEN                 0            0  131072  131072   1300      0 00100 00000006 0000000000000c02 00000000 00000800      1      0 000000
";

    #[test]
    fn netstat_reads_listen_rows_by_header_names() {
        let listeners = netstat_listeners(NETSTAT).unwrap();
        assert_eq!(listeners.len(), 3);
        assert_eq!(
            listeners[0],
            Listener {
                port: 8080,
                address: "*".into(),
                family: "tcp4".into(),
                pid: 1101
            }
        );
        assert_eq!(listeners[1].family, "tcp6,tcp4");
        assert_eq!(listeners[1].pid, 1);
        assert_eq!(listeners[2].address, "::1");
        assert_eq!(listeners[2].port, 6379);
    }

    /// 위 `NETSTAT`과 같은 행을 macOS 26 형식(`process:pid`)으로 적었다. 헤더의 주소 열은 행보다 넓다.
    const NETSTAT_26: &str = "\
Active Internet connections (including servers)
Proto Recv-Q Send-Q  Local Address                                 Foreign Address                               (state)          rxbytes      txbytes  rhiwat  shiwat          process:pid    state  options           gencnt    flags   flags1 usecnt rtncnt fltrs
tcp4       0      0  127.0.0.1.5173         127.0.0.1.50122        ESTABLISHED          512         2048  131072  131072 Sample Viewer He:2102   00102 00000000 0000000000000a01 00000080 04000900      1      0 000001
tcp4       0      0  *.8080                 *.*                    LISTEN                 0            0  131072  131072 Sample Helper (R:1101   00180 00000006 0000000000000b01 00000000 00000900      1      0 000000
tcp6       0      0  *.22                   *.*                    LISTEN                 0            0  131072  131072          launchd:1      00180 00000006 00000000000000ab 00000000 00000800      1      0 000000
tcp4       0      0  *.22                   *.*                    LISTEN                 0            0  131072  131072          launchd:1      00180 00000006 00000000000000ac 00000000 00000900      1      0 000000
tcp6       0      0  ::1.6379               *.*                    LISTEN                 0            0  131072  131072                 :1300   00100 00000006 0000000000000c02 00000000 00000800      1      0 000000
";

    #[test]
    fn netstat_reads_the_macos_26_process_column_like_the_pid_column() {
        // 공백이 든 이름(8080)과 빈 이름(6379)도 macOS 15 형식과 같은 결과가 된다.
        assert_eq!(
            netstat_listeners(NETSTAT_26).unwrap(),
            netstat_listeners(NETSTAT).unwrap()
        );
    }

    #[test]
    fn netstat_process_cells_are_read_from_the_right() {
        let header = "Proto Local Address (state) process:pid state flags";
        let text = format!(
            "{header}\n\
             tcp4 *.5000 LISTEN a:b c:42 00100 0\n\
             tcp4 *.5001 LISTEN no-colon 00100 0\n\
             tcp4 *.5002 LISTEN name:x 00100 0\n\
             tcp4 *.5003 LISTEN short:44\n\
             tcp4 *.5004\n"
        );
        let listeners = netstat_listeners(&text).unwrap();
        let found: Vec<(u16, u32)> = listeners.iter().map(|l| (l.port, l.pid)).collect();
        // 이름 안의 콜론은 마지막 것만 본다. 콜론이 없거나 PID가 숫자가 아니면 버린다.
        // 뒤 열이 모자란 행은 프로세스 칸이 제자리에 있으면 읽는다.
        assert_eq!(found, [(5000, 42), (5003, 44)]);
    }

    #[test]
    fn netstat_prefers_the_pid_column_when_both_exist() {
        let text = "Proto Local Address (state) pid process:pid\ntcp4 *.5000 LISTEN 7 x:8\n";
        assert_eq!(netstat_listeners(text).unwrap()[0].pid, 7);
    }

    #[test]
    fn netstat_without_pid_column_is_an_error() {
        let error =
            netstat_listeners("Proto Recv-Q Send-Q  Local Address  Foreign Address  (state)\n")
                .unwrap_err();
        assert!(error.contains("`pid`") && error.contains("`process:pid`"));
        assert!(netstat_listeners("").is_err());
    }

    #[test]
    fn ps_keeps_command_spacing_and_joins_lstart() {
        let text =
            "  2101  2100  2100   501 ttys001  dev  Wed Nov  4 09:00:01 2026 sh -c vite  --host\n\
                     bad line\n";
        let (rows, skipped) = ps_rows(text);
        assert_eq!(skipped, 1);
        assert_eq!(
            rows[0],
            ProcessRow {
                pid: 2101,
                ppid: 2100,
                pgid: 2100,
                uid: 501,
                tty: "ttys001".into(),
                user: "dev".into(),
                started_at: "Wed Nov 4 09:00:01 2026".into(),
                command: "sh -c vite  --host".into(),
            }
        );
    }

    #[test]
    fn launchctl_services_reads_only_running_jobs_in_the_services_block() {
        let text = "system = {\n\
                    \tactive count = 3\n\
                    \tservices = {\n\
                    \t\t       0      -         com.example.idle\n\
                    \t\t    1100      -         sh.brew.nginx\n\
                    \t\t     147     78         com.apple.Kerberos.kdc\n\
                    \t}\n\
                    \tdisabled services = {\n\
                    \t\t\"sh.brew.nginx\" => enabled\n\
                    \t}\n\
                    }\n";
        assert_eq!(
            launchctl_services(text),
            vec![
                LaunchdJob {
                    pid: 1100,
                    label: "sh.brew.nginx".into()
                },
                LaunchdJob {
                    pid: 147,
                    label: "com.apple.Kerberos.kdc".into()
                },
            ]
        );
    }

    #[test]
    fn launchctl_detail_reads_top_level_values_and_arguments() {
        let text = "system/sh.brew.nginx = {\n\
                    \tactive count = 1\n\
                    \tpath = /Library/LaunchDaemons/sh.brew.nginx.plist\n\
                    \ttype = LaunchDaemon\n\
                    \tstate = running\n\
                    \n\
                    \tprogram = /opt/homebrew/opt/nginx/bin/nginx\n\
                    \targuments = {\n\
                    \t\t/opt/homebrew/opt/nginx/bin/nginx\n\
                    \t\t-g\n\
                    \t\tdaemon off;\n\
                    \t}\n\
                    \n\
                    \tworking directory = /opt/homebrew\n\
                    \tenvironment = {\n\
                    \t\tpid => 99\n\
                    \t}\n\
                    \tpid = 1100\n\
                    }\n";
        let detail = launchctl_detail(text);
        assert_eq!(
            detail.path.as_deref(),
            Some("/Library/LaunchDaemons/sh.brew.nginx.plist")
        );
        assert_eq!(
            detail.executable(),
            Some("/opt/homebrew/opt/nginx/bin/nginx")
        );
        assert_eq!(
            detail.arguments,
            ["/opt/homebrew/opt/nginx/bin/nginx", "-g", "daemon off;"]
        );
        assert_eq!(detail.working_directory.as_deref(), Some("/opt/homebrew"));
        assert_eq!(detail.state.as_deref(), Some("running"));
        assert_eq!(detail.pid, Some(1100));
    }

    #[test]
    fn lsof_maps_pids_to_paths() {
        let cwd =
            lsof_cwd("p2102\nfcwd\nn/Users/dev/work/shop web\np2202\nfcwd\nn/Users/dev/work/api\n");
        assert_eq!(cwd[&2102], "/Users/dev/work/shop web");
        assert_eq!(cwd[&2202], "/Users/dev/work/api");
    }

    #[test]
    fn tdev_numbers_become_terminal_names() {
        assert_eq!(tty_name("16/1"), "ttys001");
        assert_eq!(tty_name("16/123"), "ttys123");
        assert_eq!(tty_name("??"), "??");
        assert_eq!(tty_name("ttys004"), "ttys004");
        assert_eq!(tty_name("12/0"), "12/0");
        let (rows, skipped) = ps_rows(
            "  2101  2100  2101   501 16/7     dev      Wed Nov 18 09:00:00 2026 node a.js",
        );
        assert_eq!(skipped, 0);
        assert_eq!(rows[0].tty, "ttys007");
    }
}
