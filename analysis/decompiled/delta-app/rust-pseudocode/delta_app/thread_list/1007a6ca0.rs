// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_list::ThreadList>::scroll_to_thread
// Address: 0x1007a6ca0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList16scroll_to_thread(mut a0: *mut (), mut a1: u64)
{
  let mut v1: [i32; 5]; // stack - 0x34 | w8
  let mut v2: i64; // x1 | x20
  let mut v3: [u8; 16]; // x1:x0
  
  v3 = __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList20row_index_for_thread(*((a0 as i64 + 0x4f8) as *mut u64),*((a0 as i64 + 0x500) as *mut u64),a1);
  v2 = SUB168(v3,8);
  if SUB168(v3,0) != 1 {
    return;
  }
  __RNvMs3_NtNtCsknDSj2gI8Pz_4gpui8elements4listNtB5_9ListState15bounds_for_item(v1,a0 as i64 + 0x658,v2);
  if v1[0] != 0 {
    __RNvMs3_NtNtCsknDSj2gI8Pz_4gpui8elements4listNtB5_9ListState21scroll_to_reveal_item(a0 as i64 + 0x658,v2); // tail-call
    return;
  }
  __RNvMs3_NtNtCsknDSj2gI8Pz_4gpui8elements4listNtB5_9ListState9scroll_to(0,a0 as i64 + 0x658,v2 - (v2 != 0) as u64); // tail-call
  return;
}
