import Foundation

/// IME 文件日志（默认只记关键事件：启动、词库初始化、单实例保护等）。
///
/// 容量与磨损（1.0.3 改）：
/// - 热路径定位/候选刷新日志改走 `debug(...)`，默认关闭（需要排障时
///   `defaults write com.office.deskcap.inputmethod.symi IMEDebugLog -bool true` 并重启输入法）；
///   关闭时主线程**不拼字符串、不入队**（`@autoclosure` 延迟求值）。
/// - 超上限改为 **rename 成 `ime.log.1`（O(1) 原子改名）**，不再「全读文件 → 取后半 → 整文件重写」
///   （旧实现每 256 KB 整写一次，持续打字时写放大明显）。日志目录 0700、文件 0600。
enum IMELog {
  private static let maxBytes = 512 * 1024

  private static let debugFlag: Bool = UserDefaults.standard.bool(forKey: "IMEDebugLog")

  /// 热路径诊断日志入口；默认 `IMEDebugLog` 为 false 时调用方连 String(format:) 都不执行。
  static func debug(_ message: @autoclosure () -> String) {
    if debugFlag { write(message()) }
  }

  /// 关键事件写入（调用方少数几处，非每键）。
  static func write(_ message: String) {
    queue.async { writeSync(message) }
  }

  private static let queue = DispatchQueue(label: "deskcap.ime.log.io", qos: .utility)

  static var path: String {
    NSHomeDirectory() + "/Library/Application Support/DeskCap/logs/ime.log"
  }

  private static var backupPath: String { path + ".1" }

  private static func writeSync(_ message: String) {
    let fm = FileManager.default
    let dir = (path as NSString).deletingLastPathComponent
    try? fm.createDirectory(
      atPath: dir, withIntermediateDirectories: true,
      attributes: [.posixPermissions: 0o700])
    try? fm.setAttributes([.posixPermissions: 0o700], ofItemAtPath: dir)

    // 1.0.3 — 带日期前缀 MM-dd：跨天排查时旧格式只有 HH:mm:ss，日志行无法分清哪天。
    let fmt = DateFormatter()
    fmt.dateFormat = "MM-dd HH:mm:ss.SSS"
    let ts = fmt.string(from: Date())
    guard let data = "\(ts) \(message)\n".data(using: .utf8) else { return }

    let fd = open(path, O_CREAT | O_WRONLY | O_APPEND, 0o600)
    guard fd >= 0 else { return }
    // 必须写全 `Darwin.write` —— 本枚举的 `write(_:)` 会遮蔽 C 的同名函数。
    _ = data.withUnsafeBytes { p in
      Darwin.write(fd, p.baseAddress, data.count)
    }
    close(fd)

    rotateIfNeeded()
  }

  /// 超 512 KB 直接把当前文件 rename 成 `.1`（下次写自动新建），零全文重写。
  private static func rotateIfNeeded() {
    guard let attrs = try? FileManager.default.attributesOfItem(atPath: path),
          let size = attrs[.size] as? Int, size > maxBytes else { return }
    let fm = FileManager.default
    try? fm.removeItem(atPath: backupPath)
    try? fm.moveItem(atPath: path, toPath: backupPath)
  }
}
