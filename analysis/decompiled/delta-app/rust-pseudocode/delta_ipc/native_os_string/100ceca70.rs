// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_ipc::native_os_string::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::SliceRead>>
// Address: 0x100ceca70; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCslVgUnQAawMN_9delta_ipc16native_os_string11deserializeQINtNtCsiplOEWqr4uH_10serde_json2de12DeserializerNtNtB13_4read9SliceReadEECs8hsSsqM5tuH_9delta_app(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: u64; // x11 | x12
  let mut v2: u64; // x11
  let mut v3: u8; // w16
  let mut v4: u8; // w12 | w13 | w8
  let mut v5: i64; // stack - 0x38 | x8
  let mut v6: i64; // x13 | x8
  let mut v7: u64; // x10
  let mut v8: u64; // x12
  let mut v9: [u8; 16]; // x1:x0
  let mut v10: i64; // stack - 0x30 | x0
  let mut v11: i64; // stack - 0x28 | x9
  
  v2 = *((a1 as i64 + 0x20) as *mut u64);
  if *((a1 as i64 + 0x28) as *mut u64) < v2 {
    v6 = *((a1 as i64 + 0x18) as *mut i64);
    v7 = *((a1 as i64 + 0x28) as *mut u64) + 2;
    loop {
      v3 = *((v6 + v7 + -2) as *mut u8);
      if 0x21 <= v3 || 1 << (v3 as u64 & 0x3f) & 0x100002600 == 0 {
        if v3 == 0x6e {
          v8 = v7 - 1;
          *((a1 as i64 + 0x28) as *mut u64) = v8;
          v1 = v8;
          if v8 <= v2 {
            v1 = v2;
          }
          if v2 <= v8 { // branch-flip
// label_100cecba8:
            v5 = 5;
          }
          else {
            v4 = *((v6 + v7 + -1) as *mut u8);
            *((a1 as i64 + 0x28) as *mut u64) = v7;
            if v4 == b'u' {
              if v7 == v1 {
                /* kuna: unstructured goto to label_100cecba8 */ panic!("kuna: unstructured goto to label_100cecba8");
              }
              v4 = *((v6 + v7) as *mut u8);
              *((a1 as i64 + 0x28) as *mut u64) = v7 + 1;
              if v4 == b'l' {
                if v7 + 1 == v1 {
                  /* kuna: unstructured goto to label_100cecba8 */ panic!("kuna: unstructured goto to label_100cecba8");
                }
                v4 = *((v6 + v7 + 1) as *mut u8);
                *((a1 as i64 + 0x28) as *mut u64) = v7 + 2;
                if v4 == b'l' {
                  *a0 = -1;
                  a0[1] = a1 as i64 + 0x18;
                  a0[2] = a1 as i64;
                  return;
                }
              }
            }
            v5 = 9;
          }
          v9 = __RNvXs5_NtCsiplOEWqr4uH_10serde_json4readNtB5_9SliceReadNtB5_4Read8position();
          v10 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&mut v5,SUB168(v9,0),SUB168(v9,8));
          /* kuna: unstructured goto to label_100cecbcc */ panic!("kuna: unstructured goto to label_100cecbcc");
        }
        break;
      }
      *((a1 as i64 + 0x28) as *mut u64) = v7 - 1;
      v7 += 1;
      if !(v7 - v2 != 2) {
        break;
      }
    }
  }
  __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read9SliceReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_seqINtNvXsh_NtB1l_5implsINtNtCshxvaOLs88l5_5alloc3vec3VecpENtB1l_11Deserialize11deserialize10VecVisitorhEECs8hsSsqM5tuH_9delta_app(&mut v5,a1);
  if v5 != -1 {
    *a0 = v5;
    a0[1] = v10;
    a0[2] = v11;
    return;
  }
// label_100cecbcc:
  *a0 = -2;
  a0[1] = v10;
  return;
}
