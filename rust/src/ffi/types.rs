/// 认证类型（C ABI）
#[repr(u8)]
pub enum AuthTypeC {
    Password = 0,
    PublicKey = 1,
}
