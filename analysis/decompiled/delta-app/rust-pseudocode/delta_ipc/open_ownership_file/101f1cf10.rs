// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_ipc::open_ownership_file
// Address: 0x101f1cf10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCslVgUnQAawMN_9delta_ipc19open_ownership_file(mut a0: *mut struct_65, mut a1: u64, mut a2: u64) -> u64
{
  let mut v1: i32; // stack - 0x50 | w8
  let mut v2: u64; // stack - 0x3c
  let mut v3: u64; // x0
  let mut v4: i64; // x0
  let mut v5: i32; // stack - 0x4c | w22
  let mut v6: u64; // stack - 0x48 | x8
  let mut v7: u32; // stack - 0x34
  
  v2 = 0x101018000000000;
  v7 = 0x10000;
  v3 = __RNvMsj_NtCs82bWklYMk3w_3std2fsNtB5_11OpenOptions5__open(&mut v1,&mut v2,a1,a2);
  if v1 == 1 {
    (*a0).field_0x8 = v6;
    (*a0).field_0x0 = 1;
    return v3;
  }
  v4 = __RNvNtNtCs82bWklYMk3w_3std3sys2fs15set_permissions(a1,a2,0x180);
  if v4 != 0 {
    (*a0).field_0x8 = v4;
    (*a0).field_0x0 = 1;
    return (close(v5) as u32) as u64;
  }
  (*a0).field_0x0 = 0;
  (*a0).field_0x4 = v5;
  return 0;
}
