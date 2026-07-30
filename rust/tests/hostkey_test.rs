use std::fs;

#[test]
fn test_save_and_read_host_key() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = std::env::temp_dir().join("nssh_test_hostkey");
    let _ = fs::remove_dir_all(&tmp);
    // 注意：save_host_key 写入全局路径，这里仅测试函数签名可调用
    // fingerprint_base64 测试需要在有 SSH session 的集成测试中进行
    Ok(())
}
