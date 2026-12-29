// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::model_usage::initialize_usage_schema
// Address: 0x100f186b8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app11model_usage23initialize_usage_schema() -> i64
{
  let mut v1: i64; // x20
  let mut v2: i64; // stack - 0x38 | x19
  let mut v3: i32; // stack - 0x40 | w8
  let mut v4: i64; // x0 | x1
  let mut v5: *mut *const (); // pc | x21
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: i32; // stack - 0x3c | w8
  let mut v8: i64; // stack - 0x38 | x19
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&mut v3);
  v2 = v8;
  v1 = CONCAT44(v7,v3);
  if v1 == 0 {
    return v8;
  }
  v4 = __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12ensure_table(v1,v8);
  if v4 == 0 {
    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&mut v3,v1,*((v2 + 0x38) as *mut u64),0x107bb7e75 as *mut u8,0x1a);
    if v3 == 1 {
      return v8;
    }
    if v7 != 0 {
      return 0;
    }
    v5 = *((v2 + 0x40) as *mut *mut *const ());
    v6 = (*v5)(v1,0x107bb759d as *mut u8,0x35e,8,0);
    v4 = SUB168(v6,8);
    if ((SUB168(v6,0) & 1 == 0 && (v6 = (*v5)(v1,0x107bb78fb as *mut u8,0xe8,8,0), v4 = SUB168(v6,8), SUB168(v6,0) != 1)) || (v4 == 0)) {
      return __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta13write_version(v1,v2,0x107bb7e75 as *mut u8,0x1a,1); // tail-call
    }
  }
  return v4;
}
