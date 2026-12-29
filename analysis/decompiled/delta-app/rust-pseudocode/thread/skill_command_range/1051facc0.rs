// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::skill_command_range
// Address: 0x1051facc0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsd3o7nXBhynO_6thread19skill_command_range(mut a0: *mut u64, mut a1: u64, mut a2: i64, mut a3: *mut ())
{
  let mut v1: u8; // w11
  let mut v2: *mut u8; // stack - 0x68 | x10 | x11 | x8 | x9
  let mut v3: [i64; 3]; // stack - 0x238 | x8
  let mut v4: u32; // w0 | w21 | w8 | w9
  let mut v5: u32; // w0 | w8
  let mut v6: u64; // x0 | x22 | x25 | x8
  let mut v7: *mut u8; // stack - 0x78 | stack - 0x80 | x0 | x10 | x11 | x8 | x9
  let mut v8: u64; // x0 | x22
  let mut v9: u64; // x0 | x21
  let mut v10: u8; // w0 | w10 | w8
  let mut v11: u8; // w10 | w11
  let mut v12: i64; // x24
  let mut v13: bool; // w26
  let mut v14: [u8; 16]; // x1:x0
  let mut v15: i32; // stack - 0x220 | w8
  let mut v16: *mut u8; // stack - 0x80 | x0
  let mut v17: *mut u8; // stack - 0x78 | x10 | x11 | x8 | x9
  let mut v18: *mut u8; // stack - 0x70 | x8
  let mut v19: *mut u8; // stack - 0x68 | x10 | x11 | x8 | x9
  
  if (__RNvCswNYa5su7Pa_12agent_skills21is_land_request_skill(a3) & 1 != 0 && (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2,0x1090f13aa,0x1d) != 0)) {
    if a2 + 0x1d != __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1) {
      __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14chars_in_range(v3,a1,a2 + 0x1d,__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1));
      v6 = __RNCNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB7_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14chars_in_ranges_0Csd3o7nXBhynO_6thread(v3);
      v4 = v6 as u32;
      if (v4 == 0xffffffff || (((v4 != 0x20 && (5 <= v4 - 9)) && ((v4 <= 0x84 || (__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data11white_space6lookup(v6) & 1 == 0)))))) {
        /* kuna: unstructured goto to label_1051fad84 */ panic!("kuna: unstructured goto to label_1051fad84");
      }
    }
    a0[1] = a2;
    a0[2] = a2 + 0x1d;
// label_1051fb05c:
    v6 = 1;
  }
  else {
// label_1051fad84:
    if (__RNvCswNYa5su7Pa_12agent_skills19is_delta_help_skill(a3) & 1 != 0 && (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2,0x1090f13c7,1) != 0)) {
      if a2 != 0 {
        __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot23reversed_chars_in_range(v3,a1,0,a2);
        loop {
          if v16 != core::ptr::null_mut__ {
            if v16 != v17 {
              v10 = v17[-1];
              v8 = (v10 as u8) as u64;
              v7 = &mut v17[-1];
              v2 = v19;
              if b'\0' <= (v10 as u8) {
                /* kuna: unstructured goto to label_1051faef4 */ panic!("kuna: unstructured goto to label_1051faef4");
              }
              v10 = v17[-2];
              v7 = &mut v17[-2];
              if 0xc0 <= (v10 as u8) {
                /* kuna: unstructured goto to label_1051faed8 */ panic!("kuna: unstructured goto to label_1051faed8");
              }
              v11 = v17[-3];
              v7 = &mut v17[-3];
              if 0xc0 <= (v11 as u8) {
                /* kuna: unstructured goto to label_1051faee0 */ panic!("kuna: unstructured goto to label_1051faee0");
              }
              v17 = &mut v17[-4];
              v1 = *v17;
              /* kuna: unstructured goto to label_1051faecc */ panic!("kuna: unstructured goto to label_1051faecc");
            }
            v16 = core::ptr::null_mut__;
          }
          if v3[0] == -1 {
            /* kuna: unstructured goto to label_1051fae24 */ panic!("kuna: unstructured goto to label_1051fae24");
          }
          v14 = __RNvXsi_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_23ReversedRopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCsd3o7nXBhynO_6thread(v3);
          v7 = SUB168(v14,0);
          if v7 == core::ptr::null_mut__ {
            break;
          }
          v17 = &mut v7[SUB168(v14,8)];
          v16 = v7;
        }
        if (v3[0] != -1 && (v15 != 0)) {
          v15 = 0;
        }
        v3[0] = -1;
// label_1051fae24:
        if (v18 != core::ptr::null_mut__ && (v18 != v19)) {
          v10 = v19[-1];
          v8 = (v10 as u8) as u64;
          v7 = v17;
          v2 = &mut v19[-1];
          if (v10 as u8) <= 0xff {
            v10 = v19[-2];
            v2 = &mut v19[-2]; // branch-flip
            if 0xc0 <= (v10 as u8) {
// label_1051faed8:
              v19 = v2;
              v17 = v7;
              v5 = v8 as u32;
              v4 = v10 & 0x1f;
            }
            else {
              v11 = v19[-3];
              v2 = &mut v19[-3]; // branch-flip
              if 0xc0 <= (v11 as u8) {
// label_1051faee0:
                v19 = v2;
                v17 = v7;
                v5 = v8 as u32;
                v4 = v11 & 0xf;
              }
              else {
                v19 = &mut v19[-4];
                v1 = *v19;
// label_1051faecc:
                v5 = v8 as u32;
                v4 = v11 & 0x3f | (v1 & 7) << 6;
              }
              v4 = v10 & 0x3f | v4 << 6;
            }
            v8 = (v5 & 0x3f | v4 << 6) as u64;
            v7 = v17;
            v2 = v19;
          }
// label_1051faef4:
          v19 = v2;
          v17 = v7;
          v4 = v8 as u32;
          if ((v4 - 9 <= 4 || (v4 == 0x20)) || ((0x85 <= v4 && (__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data11white_space6lookup(v8) & 1 != 0)))) {
            /* kuna: unstructured goto to label_1051faf00 */ panic!("kuna: unstructured goto to label_1051faf00");
          }
        }
        /* kuna: unstructured goto to label_1051faf68 */ panic!("kuna: unstructured goto to label_1051faf68");
      }
// label_1051faf00:
      v12 = 5;
      v6 = 0x1090f13ca;
      if __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2 + 1,0x1090f13ca,5) == 0 {
        v6 = 0x1090f13cf;
      }
      v13 = 1;
      v8 = a2 + 6;
      if v8 <= (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1) as u64) {
// label_1051fafc0:
        if __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2 + 1,v6,v12) != 0 {
          if (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1) as u64) <= v8 {
            /* kuna: unstructured goto to label_1051fb058 */ panic!("kuna: unstructured goto to label_1051fb058");
          }
          __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14chars_in_range(v3,a1,v8,__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1));
          v9 = __RNCNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB7_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14chars_in_ranges_0Csd3o7nXBhynO_6thread(v3);
          v4 = v9 as u32;
          if v4 != 0xffffffff {
            if v13 {
              if (0x1a <= (v4 & 0x1fffdf) - 0x41 && (10 <= v4 - 0x30)) {
                if 0xaa <= v4 { // branch-flip
                  if (__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data10alphabetic11lookup_slow(v4) & 1 == 0 && ((v4 <= 0xb1 || (__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data1n11lookup_slow(v9) & 1 == 0)))) {
                    /* kuna: unstructured goto to label_1051fb058 */ panic!("kuna: unstructured goto to label_1051fb058");
                  }
                }
                else if v4 != 0x5f {
// label_1051fb058:
                  a0[1] = a2;
                  a0[2] = v8;
                  /* kuna: unstructured goto to label_1051fb05c */ panic!("kuna: unstructured goto to label_1051fb05c");
                }
              }
            }
            else {
              if (v4 - 9 <= 4 || (v4 == 0x20)) {
                /* kuna: unstructured goto to label_1051fb058 */ panic!("kuna: unstructured goto to label_1051fb058");
              }
              if 0x85 <= v4 {
                v5 = v4 >> 8;
                if 0x20 <= v5 { // branch-flip
                  if v5 == 0x20 {
                    v10 = (WHITESPACE_MAP[v9 & 0xff] as u8) >> 1;
                    /* kuna: unstructured goto to label_1051fb12c */ panic!("kuna: unstructured goto to label_1051fb12c");
                  }
                  if (v5 == 0x30 && (v4 == 0x3000)) {
                    /* kuna: unstructured goto to label_1051fb058 */ panic!("kuna: unstructured goto to label_1051fb058");
                  }
                }
                else if v5 != 0 { // branch-flip
                  if (v5 == 0x16 && (v4 == 0x1680)) {
                    /* kuna: unstructured goto to label_1051fb058 */ panic!("kuna: unstructured goto to label_1051fb058");
                  }
                }
                else {
                  v10 = WHITESPACE_MAP[v9 & 0xff] as u8;
// label_1051fb12c:
                  if v10 & 1 != 0 {
                    /* kuna: unstructured goto to label_1051fb058 */ panic!("kuna: unstructured goto to label_1051fb058");
                  }
                }
              }
            }
          }
        }
      }
    }
    else {
// label_1051faf68:
      if (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2,0x1090f13c8,1) & 1 != 0 || (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,a2,0x1090f13c9,1) != 0)) {
        v13 = 0;
        v6 = *((a3 as i64 + 0x30) as *mut u64);
        v12 = *((a3 as i64 + 0x38) as *mut i64);
        v8 = v12 + a2 + 1;
        if v8 <= (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1) as u64) {
          /* kuna: unstructured goto to label_1051fafc0 */ panic!("kuna: unstructured goto to label_1051fafc0");
        }
      }
    }
    v6 = 0;
  }
  *a0 = v6;
  return;
}
