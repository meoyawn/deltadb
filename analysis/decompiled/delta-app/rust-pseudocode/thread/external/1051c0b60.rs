// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::external::tool_call::ExternalToolCallState>::name
// Address: 0x1051c0b60; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtNtCsd3o7nXBhynO_6thread8external9tool_callNtB2_21ExternalToolCallState4name() -> [u8; 16]
{
  let mut v1: [u8; 16]; // x1:x0
  let mut v2: *mut *const (); // pc
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: *mut i64; // x8
  
  v1._0_16_ = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtCshxvaOLs88l5_5alloc4sync3ArceEEE4readCsd3o7nXBhynO_6thread();
  v4 = *(*SUB168(v1._0_16_,0) as *mut *mut i64);
  if v4 == core::ptr::null_mut__ {
    v1._8_8_ = 0;
    v1._0_8_ = SUB168(v1._0_16_,8);
    return v1._0_16_ << 0x40;
  }
  v3 = *v4;
  *v4 = v3 + 1;
  if 0 <= v3 {
    return *SUB168(v1._0_16_,0);
  }
  v2 = SoftwareBreakpoint(1,0x1051c0ba4) as *mut *const (); // jump-as-call
  return (*v2)();
}
