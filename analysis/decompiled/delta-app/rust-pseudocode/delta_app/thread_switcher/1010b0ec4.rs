// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_switcher::ThreadSwitcher>::new
// Address: 0x1010b0ec4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app15thread_switcherNtB2_14ThreadSwitcher3new(mut a0: *mut struct_41, mut a1: *mut u64, mut a2: u64, mut a3: i64, mut a4: *mut u64)
{
  let mut v1: u64; // x10 | x9
  let mut v2: u64; // x10 | x23 | x9
  let mut v3: u64; // d0 | stack - 0x90
  let mut v4: u64; // stack - 0x58 | x0 | x21
  let mut v5: u64; // x0 | x21
  let mut v6: u64; // x8
  let mut v7: *mut u64; // x8
  let mut v8: u8; // w24
  let mut v9: u32; // w25
  let mut v10: u64; // q0
  let mut v11: [u8; 16]; // x1:x0
  let mut v12: u64; // d0 | q0 | stack - 0x88
  let mut v13: u64; // d1 | q0 | stack - 0x80
  let mut v14: [u8; 16]; // q1 | stack - 0x78
  let mut v15: [u8; 16]; // q0 | stack - 0x68
  
  v8 = *((a3 + 0x228f) as *mut u8);
  if (((v8 != *((a3 + 0x2290) as *mut u8) || (v8 & 1 != 0)) || (*((a3 + 0x2291) as *mut u8) != *((a3 + 0x2292) as *mut u8))) || ((*((a3 + 0x2291) as *mut u8) & 1 != 0 || (*((a3 + 0x2293) as *mut u8) == 0x1)))) {
    v9 = *((a3 + 0x2290) as *mut u32);
  }
  else {
    v8 = 2;
  }
  v6 = a1[2];
  v1 = v6 - 1;
  if a2 & 1 == 0 {
    v1 = (v6 - 1 != 0) as u64;
  }
  v2 = 0;
  if v6 != 0 {
    v2 = v1;
  }
  if v2 < v6 {
    v7 = (a1[1] + v2 * 0x60) as *mut u64;
    v12 = *v7;
    v13 = v7[1];
    v14._0_16_ = *(&mut v7[2] as *mut [u8; 16]);
    v15._0_16_ = *(&mut v7[4] as *mut [u8; 16]);
    v3 = 0;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app15thread_switcher14ThreadSwitcherE4emitNtBV_19ThreadSwitcherEventEBX_(a4,&mut v3);
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v3,*a4,0x10957c418);
  v11 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app15thread_switcher14ThreadSwitcherE12on_focus_outNCNvMBV_BT_3new0EBX_(a4,&mut v3,a3);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v11,0),SUB168(v11,8));
  v5 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
  v4 = v5;
  __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle14scroll_to_item(&mut v4,v2);
  (*a0).field_0x18 = v3;
  (*a0).field_0x20 = v12;
  (*a0).field_0x28 = v13;
  (*a0).field_0x30 = v14._0_8_;
  v10 = a1[1];
  (*a0).field_0x0 = *a1;
  (*a0).field_0x8 = v10;
  (*a0).field_0x10 = a1[2];
  (*a0).field_0x48 = v8;
  *((*a0).field_0x49 as *mut u32) = v9;
  (*a0).field_0x38 = v5;
  (*a0).field_0x40 = v2;
  return;
}
