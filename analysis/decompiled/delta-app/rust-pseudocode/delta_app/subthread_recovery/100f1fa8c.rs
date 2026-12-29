// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::subthread_recovery::owns_recovery_execution
// Address: 0x100f1fa8c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app18subthread_recovery23owns_recovery_execution(mut a0: u64) -> u64 // return-dupe x3
{
  let mut v1: [u8; 8]; // stack - 0x228 | w8
  let mut v2: u8; // stack - 0x45 | w9
  let mut v3: [u8; 6]; // stack - 0x220
  let mut v4: u16; // stack - 0x21a
  let mut v5: u8; // stack - 0x218
  let mut v6: [u8; 5]; // stack - 0x217
  let mut v7: u16; // stack - 0x212
  let mut v8: u64; // stack - 0x210 | x2
  let mut v9: [u8; 3]; // stack - 0x208
  let mut v10: [u8; 3]; // stack - 0x205
  let mut v11: u16; // stack - 0x202
  let mut v12: [u8; 3]; // stack - 0x200
  let mut v13: u8; // stack - 0x60 | w8
  let mut v14: i64; // stack - 0x5f | x8 | x9
  let mut v15: u32; // stack - 0x57
  let mut v16: u32; // stack - 0x53
  let mut v17: i32; // stack - 0x4f | w12
  let mut v18: i64; // stack - 0x44 | x11 | x9
  let mut v19: i64; // stack - 0x3c | x10 | x11
  let mut v20: i32; // stack - 0x34 | w13
  
  __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(v1);
  if 2 <= v1[0] as u32 - 1 { // branch-flip
    if v1[0] != 5 {
      if v1[0] == 0 {
        return __RNvNtCs9gzNNEMJy83_12delta_runner14agent_messages23has_pending_agent_input(a0);
      }
      if v1[0] != 7 {
        return 0;
      }
      (**((CONCAT26(v4,v3) + 0x20) as *mut *mut *const ()))(CONCAT26(v11,CONCAT33(v10,v9)),CONCAT26(v7,CONCAT51(v6,v5)),v8);
      return 0;
    }
    v15 = ((v3 as [u8; 6]) >> 0x10) as u32;
    v14 = CONCAT26(v3 as i16,SUB76(v1._1_7_,1));
    v13 = v1._1_7_ as u8;
    v17 = ((v6 as [u8; 5]) >> 8) as i32;
    v16 = CONCAT53(v6,CONCAT12(v5,v4)) as u32;
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v2,a0);
    if v13 != v2 {
      return 0;
    }
  }
  else {
    v15 = CONCAT31(v9,((v8 as u64) >> 0x38) as u8);
    v14 = CONCAT71(v8 as [u8; 7],((v7 as u16) >> 8) as u8);
    v13 = v7 as u8;
    v17 = (CONCAT35(v12,CONCAT23(v11,v10)) >> 0x20) as i32;
    v16 = CONCAT23(v11,v10) as u32;
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v2,a0);
    if v13 != v2 {
      return 0;
    }
  }
  if v13 & 1 != 0 {
    return (v14 == v18 && CONCAT44(v16,v15) == v19) as u64;
  }
  return ((v14 == v18 && CONCAT44(v16,v15) == v19) && v17 == v20) as u64;
}
