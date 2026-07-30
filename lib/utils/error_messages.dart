/// 将 Rust ErrorCode 翻译成中文提示
String errorMessage(int code) {
  switch (code) {
    case 0:
      return '成功';
    case 1:
      return '连接超时，请检查主机地址和端口是否正确';
    case 2:
      return '认证失败，请检查用户名和密码/密钥';
    case 3:
      return '主机密钥不匹配，可能存在中间人攻击';
    case 4:
      return '网络错误，无法连接到主机';
    case 5:
      return '权限不足';
    case 6:
    default:
      return '未知错误';
  }
}
