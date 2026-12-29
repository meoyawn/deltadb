// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::escape_xml
// Address: 0x10542c748; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills10escape_xml(mut a0: *mut i64, mut a1: *mut u8, mut a2: i64)
{
  let mut v1: u64; // x9
  let mut v2: u64; // x2 | x9
  let mut v3: u32; // w11
  let mut v4: u8; // tmp
  let mut v5: u8; // w11
  let mut v6: i64; // d0 | stack - 0x78 | x10 | x9
  let mut v7: *mut u8; // stack - 0x80 | x0 | x10
  let mut v8: i64; // stack - 0x68 | stack - 0x88 | x1
  let mut v9: i64; // stack - 0x70 | x9
  let mut v10: *mut u8; // stack - 0x80 | x0 | x10
  let mut v11: u32; // w11 | w26
  let mut v12: i64; // q0 | stack - 0x70 | x9
  let mut v13: i64; // stack - 0x68 | x1 | x9
  
  v6 = 0;
  v12 = 1;
  v13 = 0;
  if a2 != 0 {
    v8 = 0;
    v9 = 1;
    v7 = a1;
    loop {
      v10 = &mut v7[1];
      v11 = *v7 as u32;
      if b'\0' <= (*v7 as u8) { // branch-flip
        if 0x27 <= v11 {
          /* kuna: unstructured goto to label_10542c868 */ panic!("kuna: unstructured goto to label_10542c868");
        }
// label_10542c8d0:
        if v11 == 0x22 {
          if ((v6 - v8) as u64) < 6 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,6,1,1);
            v8 = v13;
            v9 = v12;
          }
          *(&mut ((v9 + v8) as *mut u32)[1] as *mut u16) = 0x3b74;
          *((v9 + v8) as *mut u32) = 0x6f757126;
          /* kuna: unstructured goto to label_10542c7dc */ panic!("kuna: unstructured goto to label_10542c7dc");
        }
        if v11 != 0x26 {
          /* kuna: unstructured goto to label_10542c928 */ panic!("kuna: unstructured goto to label_10542c928");
        }
        if ((v6 - v8) as u64) < 5 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,5,1,1);
          v8 = v13;
        }
        *((v12 + v8) as *mut u32) = 0x706d6126;
        *(&mut ((v12 + v8) as *mut u32)[1] as *mut u8) = 0x3b;
        v8 += 5;
        v9 = v12;
      }
      else {
        if 0xe0 <= v11 { // branch-flip
          v3 = v7[2] & 0x3f | (v7[1] & 0x3f) << 6;
          if 0xf0 <= v11 { // branch-flip
            v10 = &mut v7[4];
            v11 = v7[3] & 0x3f | v3 << 6 | (v11 & 7) << 0x12;
          }
          else {
            v10 = &mut v7[3];
            v11 = v3 | (v11 & 0x1f) << 0xc;
          }
        }
        else {
          v10 = &mut v7[2];
          v11 = v7[1] & 0x3f | (v11 & 0x1f) << 6;
        }
        if v11 <= 0x26 {
          /* kuna: unstructured goto to label_10542c8d0 */ panic!("kuna: unstructured goto to label_10542c8d0");
        }
// label_10542c868:
        if v11 != 0x27 { // branch-flip
          if v11 != 0x3c { // branch-flip
            if v11 != 0x3e { // branch-flip
// label_10542c928:
              if 0x80 <= v11 { // branch-flip
                v1 = 3;
                if 0x10000 <= v11 {
                  v1 = 4;
                }
                v2 = 2;
                if 0x800 <= v11 {
                  v2 = v1;
                }
                if ((v6 - v8) as u64) < v2 {
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,v2,1,1);
                }
                v5 = v11 as u8 & 0x3f | 0x80;
                v7 = (v12 + v8) as *mut u8;
                v9 = v12;
                if 0x800 <= v11 { // branch-flip
                  v4 = (v11 >> 6) as u8 & 0x3f | 0x80;
                  if v11 >> 0x10 != 0 { // branch-flip
                    *v7 = (v11 >> 0x12) as u8 | 0xf0;
                    v7[1] = (v11 >> 0xc) as u8 & 0x3f | 0x80;
                    v7[2] = v4;
                    v7[3] = v5;
                    v8 += 4;
                  }
                  else {
                    *v7 = (v11 >> 0xc) as u8 | 0xe0;
                    v7[1] = v4;
                    v7[2] = v5;
                    v8 += 3;
                  }
                }
                else {
                  *v7 = (v11 >> 6) as u8 | 0xc0;
                  v7[1] = v5;
                  v8 += 2;
                }
              }
              else {
                if v6 == v8 {
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,1,1,1);
                }
                *((v12 + v8) as *mut u8) = v11 as u8;
                v8 += 1;
                v9 = v12;
              }
            }
            else {
              if ((v6 - v8) as u64) < 4 {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,4,1,1);
                v8 = v13;
                v9 = v12;
              }
              *((v9 + v8) as *mut u32) = 0x3b746726;
              v8 += 4;
            }
          }
          else {
            if ((v6 - v8) as u64) < 4 {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,4,1,1);
              v8 = v13;
            }
            *((v12 + v8) as *mut u32) = 0x3b746c26;
            v8 += 4;
            v9 = v12;
          }
        }
        else {
          if ((v6 - v8) as u64) < 6 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v8,6,1,1);
            v8 = v13;
            v9 = v12;
          }
          *(&mut ((v9 + v8) as *mut u32)[1] as *mut u16) = 0x3b73;
          *((v9 + v8) as *mut u32) = 0x6f706126;
// label_10542c7dc:
          v8 += 6;
        }
      }
      v7 = v10;
      v13 = v8;
      if !(v10 != &mut a1[a2]) {
        break;
      }
    }
  }
  *a0 = v6;
  a0[1] = v12;
  a0[2] = v13;
  return;
}
