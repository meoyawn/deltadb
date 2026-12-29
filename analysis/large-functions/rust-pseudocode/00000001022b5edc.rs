// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1022b5edc
// Symbol: __RNvMs2_NtCs9gzNNEMJy83_12delta_runner3mcpNtB5_12McpToolCache12search_tools
// Demangled: <delta_runner::mcp::McpToolCache>::search_tools

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCs9gzNNEMJy83_12delta_runner3mcpNtB5_12McpToolCache12search_tools(mut a0: *mut i64, mut a1: *mut (), mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64)
{
  let mut v1: *mut i64; // stack - 0x2b8 | stack - 0x2d8 | stack - 0x88 | x10 | x20 | x24 | x8
  let mut v2: *mut u32; // x8
  let mut v3: i32; // stack - 0x2e4 | w21 | w8 | w9
  let mut v4: u8; // w22 | w23
  let mut v5: u8; // w21 | w22
  let mut v6: u8; // w20 | w21
  let mut v7: u8; // w21 | w22
  let mut v8: [u8; 16]; // q0 | q8 | stack - 0x250 | stack - 0x258 | x8
  let mut v9: [u8; 16]; // d0 | q1 | stack - 0x240 | stack - 0x248 | x1
  let mut v10: [u8; 16]; // d0 | q0 | q2 | stack - 0x210 | stack - 0x218
  let mut v11: [u8; 16]; // d0 | q0 | q4 | stack - 0x200 | stack - 0x208
  let mut v12: [u8; 16]; // d0 | q0 | q3 | stack - 0x1c0 | stack - 0x1c8
  let mut v13: u64; // d0 | ram 0x10778cc88 | stack - 0x2d0
  let mut v14: u64; // stack - 0x2a0 | x20
  let mut v15: u64; // stack - 0x170 | stack - 0x310 | x8 | x9
  let mut v16: *mut i64; // stack - 0x88 | x20 | x24 | x25 | x26
  let mut v17: *mut i64; // stack - 0x88 | x20 | x24 | x25 | x26
  let mut v18: *mut u8; // d0 | stack - 0x180 | stack - 0x98 | x0 | x19 | x9
  let mut v19: i64; // q0 | stack - 0xf8
  let mut v20: i64; // d0 | stack - 0x2b0 | x8
  let mut v21: i64; // stack - 0xa0 | x1 | x8
  let mut v22: [*mut i64; 3]; // stack - 0x88 | x20 | x21 | x24 | x25 | x26 | x8
  let mut v23: i64; // d0 | q1 | stack - 0x1d0
  let mut v24: *mut i64; // stack - 0x178 | stack - 0x278 | x20 | x23
  let mut v25: *mut u8; // stack - 0x290 | x0 | x20
  let mut v26: *mut u8; // stack - 0x180 | stack - 0x98 | x0 | x19
  let mut v27: *mut *mut u8; // x0
  let mut v28: i64; // stack - 0x158 | x0 | x1 | x21 | x25 | x26 | x27 | x8
  let mut v29: bool; // w8
  let mut v30: *mut i64; // stack - 0x260 | stack - 0x318 | x8
  let mut v31: i64; // stack - 0x160 | stack - 0x258 | stack - 0x288 | stack - 0x2a0 | x0 | x1 | x20 | x23 | x24 | x8
  let mut v32: *mut [u8; 16]; // x8
  let mut v33: i64; // stack - 0x2e0 | x24 | x26 | x8
  let mut v34: i64; // x8
  let mut v35: *mut i64; // stack - 0x270 | stack - 0x2f8 | stack - 0x308 | x20 | x8 | x9
  let mut v36: *mut i64; // stack - 0x178 | stack - 0x270 | stack - 0x2a8 | stack - 0x2b8 | stack - 0x2f8 | stack - 0x308 | stack - 0x88 | x20 | x21 | x23 | x24 | x8 | x9
  let mut v37: *mut (); // x20 | x25
  let mut v38: u64; // x2 | x21 | x27
  let mut v39: *mut u64; // x22
  let mut v40: u64; // x2 | x20 | x21 | x23 | x27 | x28
  let mut v41: u64; // stack - 0x90 | x20 | x23 | x24 | x26 | x27
  let mut v42: u64; // x23 | x27 | x28
  let mut v43: u32; // s0 | s8 | w8
  let mut v44: u32; // s0 | stack - 0x2d0
  let mut v45: *mut i64; // stack - 0x2a8 | stack - 0x2b8 | stack - 0x2d8 | x10 | x8 | x9
  let mut v46: *mut i64; // q0 | stack - 0x2a8 | stack - 0x2b8 | x9
  let mut v47: [u8; 16]; // d1 | q0 | q1 | ram 0x107e08cf0 | stack - 0x2a0 | x20 | x8
  let mut v48: *mut u8; // d0 | stack - 0x290 | x0 | x20
  let mut v49: i64; // q0 | stack - 0x288 | x23
  let mut v50: i64; // stack - 0x170 | stack - 0x280 | stack - 0x300 | stack - 0x310 | x8 | x9
  let mut v51: *mut i64; // stack - 0x178 | stack - 0x270 | stack - 0x2f8 | stack - 0x308 | x20 | x23 | x8 | x9
  let mut v52: *mut u8; // stack - 0x180 | stack - 0x268 | x19
  let mut v53: *mut i64; // stack - 0x260 | stack - 0x318 | x8
  let mut v54: i64; // stack - 0x258 | x8
  let mut v55: u64; // stack - 0x250
  let mut v56: i64; // stack - 0x248 | x1
  let mut v57: i64; // d0 | stack - 0x240
  let mut v58: i64; // d0 | q0 | stack - 0x238
  let mut v59: i64; // d0 | q0 | stack - 0x230 | x1
  let mut v60: i64; // d1 | q0 | stack - 0x228
  let mut v61: i64; // d0 | q1 | stack - 0x220
  let mut v62: i64; // q0 | stack - 0x218 | x1
  let mut v63: i64; // d0 | stack - 0x210
  let mut v64: i64; // q0 | stack - 0x208
  let mut v65: i64; // d0 | stack - 0x200 | x1
  let mut v66: i64; // d2 | q0 | stack - 0x1f8
  let mut v67: i64; // d0 | q2 | stack - 0x1f0
  let mut v68: i64; // d0 | q0 | stack - 0x1e8 | x1
  let mut v69: i64; // d0 | q0 | stack - 0x1e0
  let mut v70: i64; // d1 | q0 | stack - 0x1d8
  let mut v71: i64; // q0 | stack - 0x1c8
  let mut v72: i64; // d0 | stack - 0x1c0
  let mut v73: i64; // d2 | q0 | stack - 0x1b8
  let mut v74: i64; // d0 | q2 | stack - 0x1b0
  let mut v75: i64; // d0 | q0 | stack - 0x1a8
  let mut v76: i64; // d0 | q0 | stack - 0x1a0
  let mut v77: i64; // d1 | q0 | stack - 0x198
  let mut v78: i64; // d0 | q1 | stack - 0x190
  let mut v79: i64; // q0 | stack - 0x188 | x9
  let mut v80: *mut i64; // q0 | stack - 0x178 | x20 | x23
  let mut v81: [u8; 16]; // q0 | stack - 0x170 | stack - 0x310 | x1 | x8 | x9
  let mut v82: i64; // d0 | stack - 0x160 | x20
  let mut v83: i64; // q0 | stack - 0x158 | x1 | x21
  let mut v84: i64; // d0 | stack - 0x150
  let mut v85: i64; // q0 | stack - 0x148
  let mut v86: i64; // d0 | stack - 0x140 | x1
  let mut v87: i64; // q0 | stack - 0x138
  let mut v88: i64; // d0 | stack - 0x130
  let mut v89: i64; // q0 | stack - 0x128 | x1
  let mut v90: i64; // d0 | stack - 0x120
  let mut v91: i64; // q0 | stack - 0x118
  let mut v92: i64; // d0 | stack - 0x110 | x1
  let mut v93: i64; // q0 | stack - 0x108
  let mut v94: i64; // d0 | stack - 0x100
  let mut v95: i64; // d0 | stack - 0xf0
  let mut v96: i64; // q0 | stack - 0xe8
  let mut v97: i64; // d0 | stack - 0xe0
  let mut v98: i64; // q0 | stack - 0xd8
  let mut v99: i64; // d0 | stack - 0xd0
  let mut v100: i64; // q0 | stack - 0xc8
  let mut v101: i64; // d0 | stack - 0xc0
  let mut v102: i64; // q0 | stack - 0xb8
  let mut v103: i64; // stack - 0xb0 | x10
  let mut v104: *mut u8; // stack - 0x98 | x0 | x8
  let mut v105: u64; // stack - 0x90 | x1 | x20 | x8
  
  __RNvMs2_NtCs9gzNNEMJy83_12delta_runner3mcpNtB5_12McpToolCache10rank_tools(&mut v18,*((a1 as i64 + 0x10) as *mut u64),a2,a3,a4,a5);
  v31 = v82;
  v36 = v80;
  v26 = v18;
  v15 = v81._0_8_;
  if v83 != 0 {
    v39 = (v82 + 0x20) as *mut u64;
    v28 = v83;
    loop {
      if v39[-4] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39[-3],v39[-4],1);
      }
      if v39[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v39,v39[-1],1);
      }
      v39 = &mut v39[6];
      v28 -= 1;
      if !(v28 != 0) {
        break;
      }
    }
  }
  if v81._8_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v81._8_8_ * 0x30,8);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3d,1) as *mut u8;
  v13 = dat_10778cc88;
  if v25 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x3d); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *(v25 as *mut u64) = s_107e099bb._242_8_;
  *(&mut v25[8] as *mut u64) = s_107e099bb._250_8_;
  *(&mut v25[0x10] as *mut u64) = s_107e099bb._258_8_;
  *(&mut v25[0x18] as *mut u64) = s_107e099bb._266_8_;
  *(&mut v25[0x20] as *mut u64) = s_107e099bb._274_8_;
  *(&mut v25[0x28] as *mut u64) = CONCAT35(s_107e099bb._287_3_,s_107e099bb._282_5_);
  *(&mut v25[0x2d] as *mut u64) = CONCAT53(s_107e099bb._290_5_,s_107e099bb._287_3_);
  *(&mut v25[0x35] as *mut u64) = s_107e099bb._295_8_;
  v20 = 0;
  v46 = 0x8 as *mut i64;
  v47._0_16_ = dat_107e08cf0;
  v48 = v25;
  v49 = 0x3d;
  v50 = v15;
  v30 = &mut v36[v15 * 0x1b];
  v24 = v36;
  v51 = v36;
  v52 = v26;
  v53 = v30;
  if v15 == 0 {
// label_1022b87e4:
    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCs9gzNNEMJy83_12delta_runner3mcp14DiscoveredToolENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB10_(&mut v24);
    *a0 = v20;
    a0[1] = v46 as i64;
    a0[2] = v47._0_8_;
    a0[3] = v47._8_8_;
    a0[4] = v48 as i64;
    a0[5] = v49;
    a0[6] = v50;
    return;
  }
// label_1022b604c:
  v35 = &mut v36[0x1b];
  v31 = *v36;
  v51 = v35;
  if v31 != 2 {
    v72 = v36[0x13];
    v73 = v36[0x14];
    v74 = v36[0x15];
    v75 = v36[0x16];
    v76 = v36[0x17];
    v77 = v36[0x18];
    v78 = v36[0x19];
    v79 = v36[0x1a];
    v65 = v36[0xb];
    v66 = v36[0xc];
    v67 = v36[0xd];
    v68 = v36[0xe];
    v69 = v36[0xf];
    v70 = v36[0x10];
    v23 = v36[0x11];
    v71 = v36[0x12];
    v57 = v36[3];
    v58 = v36[4];
    v59 = v36[5];
    v60 = v36[6];
    v61 = v36[7];
    v62 = v36[8];
    v63 = v36[9];
    v64 = v36[10];
    v56 = SUB168(*(&mut v36[1] as *mut [u8; 16]),8);
    v55 = SUB168(*(&mut v36[1] as *mut [u8; 16]),0);
    v14 = v47._0_8_;
    v54 = v31;
    if v47._0_8_ != 10 {
      if v47._0_8_ == v20 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs9gzNNEMJy83_12delta_runner3mcp14DiscoveredToolE8grow_oneBQ_(&mut v20);
      }
      v36 = v46;
      v45 = v46;
      v32 = &mut v46[v14 * 0x1b] as *mut [u8; 16];
      v12._8_8_ = v72;
      v12._0_8_ = v71;
      *(v32[10] as *mut i64) = v73;
      *(&mut v32[10][8] as *mut i64) = v74;
      *(v32[0xb] as *mut i64) = v75;
      *(&mut v32[0xb][8] as *mut i64) = v76;
      *(v32[0xc] as *mut i64) = v77;
      *(&mut v32[0xc][8] as *mut i64) = v78;
      v11._8_8_ = v65;
      v11._0_8_ = v64;
      *(v32[6] as *mut i64) = v66;
      *(&mut v32[6][8] as *mut i64) = v67;
      *(v32[7] as *mut i64) = v68;
      *(&mut v32[7][8] as *mut i64) = v69;
      *(v32[8] as *mut i64) = v70;
      *(&mut v32[8][8] as *mut i64) = v23;
      v32[9] = v12._0_16_;
      v10._8_8_ = v63;
      v10._0_8_ = v62;
      *(v32[2] as *mut i64) = v58;
      *(&mut v32[2][8] as *mut i64) = v59;
      *(v32[3] as *mut i64) = v60;
      *(&mut v32[3][8] as *mut i64) = v61;
      *(v32[0xd] as *mut i64) = v79;
      v32[4] = v10._0_16_;
      v32[5] = v11._0_16_;
      v8._8_8_ = v55;
      v8._0_8_ = v54;
      v9._8_8_ = v57;
      v9._0_8_ = v56;
      *v32 = v8._0_16_;
      v32[1] = v9._0_16_;
      v31 = v14 + 1;
      v47._0_8_ = v31;
      v50 = v15 - v31;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut u8;
      if v26 != core::ptr::null_mut__ {
        v21 = 0x80;
        v104 = v26;
        v22[0] = &mut v21;
        *v26 = 0x7b;
        v105 = 1;
        __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs9gzNNEMJy83_12delta_runner(v22);
        if v21 == v105 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v21,v105,1,1,1);
        }
        v104[v105] = 0x3a;
        v105 += 1;
        if v21 == v105 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v21,v105,1,1,1);
        }
        v104[v105] = 0x5b;
        v105 += 1;
        v29 = 1;
// label_1022b620c:
        v1 = v22[0];
        if !v29 {
          v28 = v22[0][2];
          if *v22[0] == v28 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
            v28 = v1[2];
          }
          *((v1[1] + v28) as *mut u8) = 0x2c;
          v1[2] = v28 + 1;
        }
        v1 = v22[0];
        v3 = *(&mut v45[0x1a] as *mut i32);
        v33 = *v45;
        v28 = v22[0][2];
        if *v22[0] == v28 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
          v28 = v1[2];
        }
        v16 = v22[0];
        *((v1[1] + v28) as *mut u8) = 0x7b;
        v1[2] = v28 + 1;
        v37 = v45[3] as *mut ();
        v41 = v45[4];
        v28 = v22[0][2];
        if *v22[0] == v28 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
          v28 = v16[2];
        }
        v1 = &mut v45[0x1b];
        *((v16[1] + v28) as *mut u8) = 0x22;
        v28 += 1;
        v16[2] = v28;
        v42 = 7;
        v25 = _tool_idserver_idserver_nameinput_schemascorequeryservercontent_;
        loop {
          v40 = 0;
          loop {
            v38 = v40;
            v44 = v13 as u32;
            if v42 == v38 {
              if v42 != 0 {
                if ((*v16 - v28) as u64) < v42 {
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v42,1,1);
                  v28 = v16[2];
                }
                memcpy((v16[1] + v28) as *mut (),v25,v42);
                v28 += v42;
                v16[2] = v28;
              }
              if *v16 == v28 {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
                v28 = v16[2];
              }
              v17 = v22[0];
              *((v16[1] + v28) as *mut u8) = 0x22;
              v16[2] = v28 + 1;
              v28 = v22[0][2];
              if *v22[0] == v28 {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
                v28 = v17[2];
              }
              v16 = v22[0];
              *((v17[1] + v28) as *mut u8) = 0x3a;
              v17[2] = v28 + 1;
              v28 = v22[0][2];
              if *v22[0] == v28 {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
                v28 = v16[2];
              }
              *((v16[1] + v28) as *mut u8) = 0x22;
              v28 += 1;
              /* kuna: unstructured goto to label_1022b6490 */ panic!("kuna: unstructured goto to label_1022b6490");
            }
            v4 = v25[v38];
            v5 = ESCAPE[v4] as u8;
            v40 = v38 + 1;
            if !(v5 == b'\0') {
              break;
            }
          }
          if v38 != 0 {
            if ((*v16 - v28) as u64) < v38 {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v38,1,1);
              v28 = v16[2];
            }
            memcpy((v16[1] + v28) as *mut (),v25,v38);
            v28 = v28 + v40 + -1;
            v16[2] = v28;
          }
          v25 = &mut v25[v40];
          v42 -= v40;
          if v5 != b'u' { // branch-flip
            if ((*v16 - v28) as u64) < 2 {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
              v28 = v16[2];
            }
            v34 = v16[1];
            *((v34 + v28) as *mut u8) = 0x5c;
            ((v34 + v28) as *mut u8)[1] = v5;
            v28 += 2;
            v16[2] = v28;
          }
          else {
            v6 = HEX_DIGITS[v4 >> 4];
            v7 = HEX_DIGITS[v4 as u64 & 0xf];
            if ((*v16 - v28) as u64) < 6 {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
              v28 = v16[2];
            }
            v2 = (v16[1] + v28) as *mut u32;
            *v2 = v44;
            *(&mut v2[1] as *mut u8) = v6;
            *((v2 as i64 + 5) as *mut u8) = v7;
            v28 += 6;
            v16[2] = v28;
          }
        }
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // return-dupe
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x3d);
    }
    if v56 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v56,1);
    }
    if v59 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v59,1);
    }
    if v62 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v62,1);
    }
    if v65 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v65,1);
    }
    if v68 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v68,1);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs9gzNNEMJy83_12delta_runner(&mut v23);
  }
  /* kuna: unstructured goto to label_1022b87e4 */ panic!("kuna: unstructured goto to label_1022b87e4");
// label_1022b6490:
  v16[2] = v28;
  v42 = 0;
  loop {
    v40 = v42;
    if v41 == v40 {
      if v41 != 0 {
        if ((*v16 - v28) as u64) < v41 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v41,1,1);
          v28 = v16[2];
        }
        memcpy((v16[1] + v28) as *mut (),v37,v41);
        v28 += v41;
        v16[2] = v28;
      }
      if *v16 == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x22;
      v16[2] = v28 + 1;
      v37 = v45[6] as *mut ();
      v41 = v45[7];
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      v16 = v22[0];
      *((v17[1] + v28) as *mut u8) = 0x2c;
      v17[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v16[2];
      }
      *((v16[1] + v28) as *mut u8) = 0x22;
      v28 += 1;
      v16[2] = v28;
      v42 = 9;
      v25 = _server_idserver_nameinput_schemascorequeryservercontent_;
      /* kuna: unstructured goto to label_1022b6678 */ panic!("kuna: unstructured goto to label_1022b6678");
    }
    v4 = *((v37 as i64 + v40) as *mut u8);
    v5 = ESCAPE[v4] as u8;
    v42 = v40 + 1;
    if !(v5 == b'\0') {
      break;
    }
  }
  if v40 != 0 {
    if ((*v16 - v28) as u64) < v40 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v40,1,1);
      v28 = v16[2];
    }
    memcpy((v16[1] + v28) as *mut (),v37,v40);
    v28 = v28 + v42 + -1;
    v16[2] = v28;
  }
  v37 = (v37 as i64 + v42) as *mut ();
  v41 -= v42;
  if v5 != b'u' { // branch-flip
    if ((*v16 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
      v28 = v16[2];
    }
    v34 = v16[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v16 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
      v28 = v16[2];
    }
    v2 = (v16[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
  }
  /* kuna: unstructured goto to label_1022b6490 */ panic!("kuna: unstructured goto to label_1022b6490");
// label_1022b6678:
  v40 = 0;
  loop {
    v38 = v40;
    if v42 == v38 {
      if v42 != 0 {
        if ((*v16 - v28) as u64) < v42 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v42,1,1);
          v28 = v16[2];
        }
        memcpy((v16[1] + v28) as *mut (),v25,v42);
        v28 += v42;
        v16[2] = v28;
      }
      if *v16 == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x22;
      v16[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      v16 = v22[0];
      *((v17[1] + v28) as *mut u8) = 0x3a;
      v17[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v16[2];
      }
      *((v16[1] + v28) as *mut u8) = 0x22;
      v28 += 1;
      /* kuna: unstructured goto to label_1022b6850 */ panic!("kuna: unstructured goto to label_1022b6850");
    }
    v4 = v25[v38];
    v5 = ESCAPE[v4] as u8;
    v40 = v38 + 1;
    if !(v5 == b'\0') {
      break;
    }
  }
  if v38 != 0 {
    if ((*v16 - v28) as u64) < v38 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v38,1,1);
      v28 = v16[2];
    }
    memcpy((v16[1] + v28) as *mut (),v25,v38);
    v28 = v28 + v40 + -1;
    v16[2] = v28;
  }
  v25 = &mut v25[v40];
  v42 -= v40;
  if v5 != b'u' { // branch-flip
    if ((*v16 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
      v28 = v16[2];
    }
    v34 = v16[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
    v16[2] = v28;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v16 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
      v28 = v16[2];
    }
    v2 = (v16[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
    v16[2] = v28;
  }
  /* kuna: unstructured goto to label_1022b6678 */ panic!("kuna: unstructured goto to label_1022b6678");
// label_1022b6850:
  v16[2] = v28;
  v42 = 0;
  loop {
    v40 = v42;
    if v41 == v40 {
      if v41 != 0 {
        if ((*v16 - v28) as u64) < v41 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v41,1,1);
          v28 = v16[2];
        }
        memcpy((v16[1] + v28) as *mut (),v37,v41);
        v28 += v41;
        v16[2] = v28;
      }
      if *v16 == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x22;
      v16[2] = v28 + 1;
      v37 = v45[9] as *mut ();
      v41 = v45[10];
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      v16 = v22[0];
      *((v17[1] + v28) as *mut u8) = 0x2c;
      v17[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v16[2];
      }
      *((v16[1] + v28) as *mut u8) = 0x22;
      v28 += 1;
      v16[2] = v28;
      v42 = 0xb;
      v25 = _server_nameinput_schemascorequeryservercontent_;
      /* kuna: unstructured goto to label_1022b6a38 */ panic!("kuna: unstructured goto to label_1022b6a38");
    }
    v4 = *((v37 as i64 + v40) as *mut u8);
    v5 = ESCAPE[v4] as u8;
    v42 = v40 + 1;
    if !(v5 == b'\0') {
      break;
    }
  }
  if v40 != 0 {
    if ((*v16 - v28) as u64) < v40 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v40,1,1);
      v28 = v16[2];
    }
    memcpy((v16[1] + v28) as *mut (),v37,v40);
    v28 = v28 + v42 + -1;
    v16[2] = v28;
  }
  v37 = (v37 as i64 + v42) as *mut ();
  v41 -= v42;
  if v5 != b'u' { // branch-flip
    if ((*v16 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
      v28 = v16[2];
    }
    v34 = v16[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v16 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
      v28 = v16[2];
    }
    v2 = (v16[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
  }
  /* kuna: unstructured goto to label_1022b6850 */ panic!("kuna: unstructured goto to label_1022b6850");
// label_1022b6a38:
  v40 = 0;
  loop {
    v38 = v40;
    if v42 == v38 {
      if v42 != 0 {
        if ((*v16 - v28) as u64) < v42 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v42,1,1);
          v28 = v16[2];
        }
        memcpy((v16[1] + v28) as *mut (),v25,v42);
        v28 += v42;
        v16[2] = v28;
      }
      if *v16 == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x22;
      v16[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      v16 = v22[0];
      *((v17[1] + v28) as *mut u8) = 0x3a;
      v17[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v16[2];
      }
      *((v16[1] + v28) as *mut u8) = 0x22;
      v28 += 1;
      /* kuna: unstructured goto to label_1022b6c10 */ panic!("kuna: unstructured goto to label_1022b6c10");
    }
    v4 = v25[v38];
    v5 = ESCAPE[v4] as u8;
    v40 = v38 + 1;
    if !(v5 == b'\0') {
      break;
    }
  }
  if v38 != 0 {
    if ((*v16 - v28) as u64) < v38 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v38,1,1);
      v28 = v16[2];
    }
    memcpy((v16[1] + v28) as *mut (),v25,v38);
    v28 = v28 + v40 + -1;
    v16[2] = v28;
  }
  v25 = &mut v25[v40];
  v42 -= v40;
  if v5 != b'u' { // branch-flip
    if ((*v16 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
      v28 = v16[2];
    }
    v34 = v16[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
    v16[2] = v28;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v16 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
      v28 = v16[2];
    }
    v2 = (v16[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
    v16[2] = v28;
  }
  /* kuna: unstructured goto to label_1022b6a38 */ panic!("kuna: unstructured goto to label_1022b6a38");
// label_1022b6c10:
  v16[2] = v28;
  v42 = 0;
  loop {
    v40 = v42;
    if v41 == v40 {
      if v41 != 0 {
        if ((*v16 - v28) as u64) < v41 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v41,1,1);
          v28 = v16[2];
        }
        memcpy((v16[1] + v28) as *mut (),v37,v41);
        v28 += v41;
        v16[2] = v28;
      }
      if *v16 == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x22;
      v16[2] = v28 + 1;
      v37 = v45[0xc] as *mut ();
      v41 = v45[0xd];
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      v16 = v22[0];
      *((v17[1] + v28) as *mut u8) = 0x2c;
      v17[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v16[2];
      }
      *((v16[1] + v28) as *mut u8) = 0x22;
      v28 += 1;
      v16[2] = v28;
      v42 = 4;
      v25 = _namedescription_;
      /* kuna: unstructured goto to label_1022b6df8 */ panic!("kuna: unstructured goto to label_1022b6df8");
    }
    v4 = *((v37 as i64 + v40) as *mut u8);
    v5 = ESCAPE[v4] as u8;
    v42 = v40 + 1;
    if !(v5 == b'\0') {
      break;
    }
  }
  if v40 != 0 {
    if ((*v16 - v28) as u64) < v40 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v40,1,1);
      v28 = v16[2];
    }
    memcpy((v16[1] + v28) as *mut (),v37,v40);
    v28 = v28 + v42 + -1;
    v16[2] = v28;
  }
  v37 = (v37 as i64 + v42) as *mut ();
  v41 -= v42;
  if v5 != b'u' { // branch-flip
    if ((*v16 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
      v28 = v16[2];
    }
    v34 = v16[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v16 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
      v28 = v16[2];
    }
    v2 = (v16[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
  }
  /* kuna: unstructured goto to label_1022b6c10 */ panic!("kuna: unstructured goto to label_1022b6c10");
// label_1022b6df8:
  v40 = 0;
  loop {
    v38 = v40;
    if v42 == v38 {
      if v42 != 0 {
        if ((*v16 - v28) as u64) < v42 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v42,1,1);
          v28 = v16[2];
        }
        memcpy((v16[1] + v28) as *mut (),v25,v42);
        v28 += v42;
        v16[2] = v28;
      }
      if *v16 == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x22;
      v16[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      v16 = v22[0];
      *((v17[1] + v28) as *mut u8) = 0x3a;
      v17[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v16[2];
      }
      *((v16[1] + v28) as *mut u8) = 0x22;
      v28 += 1;
      /* kuna: unstructured goto to label_1022b6fd0 */ panic!("kuna: unstructured goto to label_1022b6fd0");
    }
    v4 = v25[v38];
    v5 = ESCAPE[v4] as u8;
    v40 = v38 + 1;
    if !(v5 == b'\0') {
      break;
    }
  }
  if v38 != 0 {
    if ((*v16 - v28) as u64) < v38 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v38,1,1);
      v28 = v16[2];
    }
    memcpy((v16[1] + v28) as *mut (),v25,v38);
    v28 = v28 + v40 + -1;
    v16[2] = v28;
  }
  v25 = &mut v25[v40];
  v42 -= v40;
  if v5 != b'u' { // branch-flip
    if ((*v16 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
      v28 = v16[2];
    }
    v34 = v16[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
    v16[2] = v28;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v16 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
      v28 = v16[2];
    }
    v2 = (v16[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
    v16[2] = v28;
  }
  /* kuna: unstructured goto to label_1022b6df8 */ panic!("kuna: unstructured goto to label_1022b6df8");
// label_1022b6fd0:
  v16[2] = v28;
  v42 = 0;
  loop {
    v40 = v42;
    if v41 == v40 {
      if v41 != 0 {
        if ((*v16 - v28) as u64) < v41 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v41,1,1);
          v28 = v16[2];
        }
        memcpy((v16[1] + v28) as *mut (),v37,v41);
        v28 += v41;
        v16[2] = v28;
      }
      if *v16 == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x22;
      v16[2] = v28 + 1;
      v37 = v45[0xf] as *mut ();
      v41 = v45[0x10];
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      v16 = v22[0];
      *((v17[1] + v28) as *mut u8) = 0x2c;
      v17[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v16[2];
      }
      *((v16[1] + v28) as *mut u8) = 0x22;
      v28 += 1;
      v16[2] = v28;
      v42 = 0xb;
      v25 = _description_;
      /* kuna: unstructured goto to label_1022b71b8 */ panic!("kuna: unstructured goto to label_1022b71b8");
    }
    v4 = *((v37 as i64 + v40) as *mut u8);
    v5 = ESCAPE[v4] as u8;
    v42 = v40 + 1;
    if !(v5 == b'\0') {
      break;
    }
  }
  if v40 != 0 {
    if ((*v16 - v28) as u64) < v40 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v40,1,1);
      v28 = v16[2];
    }
    memcpy((v16[1] + v28) as *mut (),v37,v40);
    v28 = v28 + v42 + -1;
    v16[2] = v28;
  }
  v37 = (v37 as i64 + v42) as *mut ();
  v41 -= v42;
  if v5 != b'u' { // branch-flip
    if ((*v16 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
      v28 = v16[2];
    }
    v34 = v16[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v16 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
      v28 = v16[2];
    }
    v2 = (v16[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
  }
  /* kuna: unstructured goto to label_1022b6fd0 */ panic!("kuna: unstructured goto to label_1022b6fd0");
// label_1022b71b8:
  v40 = 0;
  loop {
    v38 = v40;
    if v42 == v38 {
      if v42 != 0 {
        if ((*v16 - v28) as u64) < v42 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v42,1,1);
          v28 = v16[2];
        }
        memcpy((v16[1] + v28) as *mut (),v25,v42);
        v28 += v42;
        v16[2] = v28;
      }
      if *v16 == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x22;
      v16[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      v16 = v22[0];
      *((v17[1] + v28) as *mut u8) = 0x3a;
      v17[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v16[2];
      }
      *((v16[1] + v28) as *mut u8) = 0x22;
      v28 += 1;
      /* kuna: unstructured goto to label_1022b7390 */ panic!("kuna: unstructured goto to label_1022b7390");
    }
    v4 = v25[v38];
    v5 = ESCAPE[v4] as u8;
    v40 = v38 + 1;
    if !(v5 == b'\0') {
      break;
    }
  }
  if v38 != 0 {
    if ((*v16 - v28) as u64) < v38 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v38,1,1);
      v28 = v16[2];
    }
    memcpy((v16[1] + v28) as *mut (),v25,v38);
    v28 = v28 + v40 + -1;
    v16[2] = v28;
  }
  v25 = &mut v25[v40];
  v42 -= v40;
  if v5 != b'u' { // branch-flip
    if ((*v16 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
      v28 = v16[2];
    }
    v34 = v16[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
    v16[2] = v28;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v16 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
      v28 = v16[2];
    }
    v2 = (v16[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
    v16[2] = v28;
  }
  /* kuna: unstructured goto to label_1022b71b8 */ panic!("kuna: unstructured goto to label_1022b71b8");
// label_1022b7390:
  v16[2] = v28;
  v42 = 0;
  loop {
    v40 = v42;
    if v41 == v40 {
      if v41 != 0 {
        if ((*v16 - v28) as u64) < v41 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v41,1,1);
          v28 = v16[2];
        }
        memcpy((v16[1] + v28) as *mut (),v37,v41);
        v28 += v41;
        v16[2] = v28;
      }
      if *v16 == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x22;
      v16[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      v16 = v22[0];
      *((v17[1] + v28) as *mut u8) = 0x2c;
      v17[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v16[2];
      }
      *((v16[1] + v28) as *mut u8) = 0x22;
      v28 += 1;
      v16[2] = v28;
      v41 = 0xc;
      v25 = _input_schemascorequeryservercontent_;
      /* kuna: unstructured goto to label_1022b7570 */ panic!("kuna: unstructured goto to label_1022b7570");
    }
    v4 = *((v37 as i64 + v40) as *mut u8);
    v5 = ESCAPE[v4] as u8;
    v42 = v40 + 1;
    if !(v5 == b'\0') {
      break;
    }
  }
  if v40 != 0 {
    if ((*v16 - v28) as u64) < v40 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v40,1,1);
      v28 = v16[2];
    }
    memcpy((v16[1] + v28) as *mut (),v37,v40);
    v28 = v28 + v42 + -1;
    v16[2] = v28;
  }
  v37 = (v37 as i64 + v42) as *mut ();
  v41 -= v42;
  if v5 != b'u' { // branch-flip
    if ((*v16 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
      v28 = v16[2];
    }
    v34 = v16[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v16 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
      v28 = v16[2];
    }
    v2 = (v16[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
  }
  /* kuna: unstructured goto to label_1022b7390 */ panic!("kuna: unstructured goto to label_1022b7390");
// label_1022b7570:
  v42 = 0;
  loop {
    v40 = v42;
    if v41 == v40 {
      if v41 != 0 {
        if ((*v16 - v28) as u64) < v41 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v41,1,1);
          v28 = v16[2];
        }
        memcpy((v16[1] + v28) as *mut (),v25,v41);
        v28 += v41;
        v16[2] = v28;
      }
      if *v16 == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x22;
      v16[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      *((v17[1] + v28) as *mut u8) = 0x3a;
      v17[2] = v28 + 1;
      v26 = __RINvXNtNtCsiplOEWqr4uH_10serde_json5value3serNtB5_5ValueNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtB7_3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs9gzNNEMJy83_12delta_runner(&mut v45[0x11],v22) as *mut u8;
      if v26 != core::ptr::null_mut__ {
        if v21 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v21,1);
        }
        /* kuna: unstructured goto to label_1022b884c */ panic!("kuna: unstructured goto to label_1022b884c");
      }
      v16 = v22[0];
      if v3 == 0 {
        /* kuna: unstructured goto to label_1022b79ec */ panic!("kuna: unstructured goto to label_1022b79ec");
      }
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v16[2];
      }
      v17 = v22[0];
      *((v16[1] + v28) as *mut u8) = 0x2c;
      v16[2] = v28 + 1;
      v28 = v22[0][2];
      if *v22[0] == v28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
        v28 = v17[2];
      }
      *((v17[1] + v28) as *mut u8) = 0x22;
      v28 += 1;
      v17[2] = v28;
      v41 = 5;
      v25 = _scorequeryservercontent_;
      /* kuna: unstructured goto to label_1022b7798 */ panic!("kuna: unstructured goto to label_1022b7798");
    }
    v4 = v25[v40];
    v5 = ESCAPE[v4] as u8;
    v42 = v40 + 1;
    if !(v5 == b'\0') {
      break;
    }
  }
  if v40 != 0 {
    if ((*v16 - v28) as u64) < v40 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,v40,1,1);
      v28 = v16[2];
    }
    memcpy((v16[1] + v28) as *mut (),v25,v40);
    v28 = v28 + v42 + -1;
    v16[2] = v28;
  }
  v25 = &mut v25[v42];
  v41 -= v42;
  if v5 != b'u' { // branch-flip
    if ((*v16 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,2,1,1);
      v28 = v16[2];
    }
    v34 = v16[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
    v16[2] = v28;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v16 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v16,v28,6,1,1);
      v28 = v16[2];
    }
    v2 = (v16[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
    v16[2] = v28;
  }
  /* kuna: unstructured goto to label_1022b7570 */ panic!("kuna: unstructured goto to label_1022b7570");
// label_1022b7798:
  v42 = 0;
  while  {
    v40 = v42;
    v41 != v40
  } {
    v4 = v25[v40];
    v5 = ESCAPE[v4] as u8;
    v42 = v40 + 1;
    if v5 != b'\0' {
      /* kuna: unstructured goto to label_1022b77b4 */ panic!("kuna: unstructured goto to label_1022b77b4");
    }
  }
  if v41 != 0 {
    if ((*v17 - v28) as u64) < v41 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,v41,1,1);
      v28 = v17[2];
    }
    memcpy((v17[1] + v28) as *mut (),v25,v41);
    v28 += v41;
    v17[2] = v28;
  }
  if *v17 == v28 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,1,1,1);
    v28 = v17[2];
  }
  v16 = v22[0];
  *((v17[1] + v28) as *mut u8) = 0x22;
  v17[2] = v28 + 1;
  v3 = *(&mut v45[0x1a] as *mut i32);
  v43 = *((v45 as i64 + 0xd4) as *mut u32);
  v8._0_16_ = ZEXT416(v43);
  v28 = v22[0][2];
  if *v22[0] == v28 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
    v43 = SUB164(v8._0_16_,0);
    v28 = v16[2];
  }
  v17 = v22[0];
  *((v16[1] + v28) as *mut u8) = 0x3a;
  v16[2] = v28 + 1;
  if (v3 != 1 || (0x7f800000 <= v43 & 0x7fffffff)) {
    v28 = v22[0][2];
    if ((*v22[0] - v28) as u64) < 4 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,4,1,1);
      v28 = v17[2];
    }
    *((v17[1] + v28) as *mut u32) = 0x6c6c756e;
    v28 += 4;
  }
  else {
    v27 = __RNvXNtCsfdWAZuCwH6v_4zmij7privatefNtB2_6Sealed20write_to_zmij_buffer(&mut v18) as *mut *mut u8;
    v41 = v27 as i64 - &mut v18 as i64;
    v28 = v17[2];
    if v41 <= ((*v17 - v28) as u64) { // branch-flip
      if v27 != &mut v18 {
        /* kuna: unstructured goto to label_1022b79d0 */ panic!("kuna: unstructured goto to label_1022b79d0");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,v41,1,1);
      v28 = v17[2];
// label_1022b79d0:
      memcpy((v17[1] + v28) as *mut (),&mut v18,v41);
    }
    v28 += v41;
  }
  v17[2] = v28;
// label_1022b79ec:
  v16 = v22[0];
  if v33 != 0 {
    v33 = v45[1];
    v28 = v22[0][2];
    if *v22[0] == v28 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
      v28 = v16[2];
    }
    v17 = v22[0];
    *((v16[1] + v28) as *mut u8) = 0x2c;
    v16[2] = v28 + 1;
    v28 = v22[0][2];
    if *v22[0] == v28 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
      v28 = v17[2];
    }
    *((v17[1] + v28) as *mut u8) = 0x22;
    v28 += 1;
    v17[2] = v28;
    v41 = 0x10;
    v37 = 0x107e08d80 as *mut ();
    loop {
      v42 = 0;
      loop {
        v40 = v42;
        if v41 == v40 {
          if v41 != 0 { // branch-flip
            if ((*v17 - v28) as u64) < v41 {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,v41,1,1);
              v28 = v17[2];
            }
            memcpy((v17[1] + v28) as *mut (),v37,v41);
            v28 += v41;
            v17[2] = v28;
            if *v17 == v28 {
// label_1022b7cb8:
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,1,1,1);
              v28 = v17[2];
            }
          }
          else if *v17 == v28 {
            /* kuna: unstructured goto to label_1022b7cb8 */ panic!("kuna: unstructured goto to label_1022b7cb8");
          }
          v16 = v22[0];
          *((v17[1] + v28) as *mut u8) = 0x22;
          v17[2] = v28 + 1;
          v28 = v22[0][2];
          if *v22[0] == v28 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
            v28 = v16[2];
          }
          v17 = v22[0];
          *((v16[1] + v28) as *mut u8) = 0x3a;
          v16[2] = v28 + 1;
          v28 = __RNvXsu_Cs2MeReHPYDMD_4itoayNtB5_8Unsigned3fmt(v33,&mut v18);
          v41 = 0x14 - v28;
          v33 = v17[2];
          if v41 <= ((*v17 - v33) as u64) { // branch-flip
            if v28 != 0x14 {
              /* kuna: unstructured goto to label_1022b7c44 */ panic!("kuna: unstructured goto to label_1022b7c44");
            }
          }
          else {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v33,0x14 - v28,1,1);
            v33 = v17[2];
// label_1022b7c44:
            memcpy((v17[1] + v33) as *mut (),(&mut v18 as i64 + v28) as *mut (),v41);
          }
          v17[2] = v33 + v41;
          /* kuna: unstructured goto to label_1022b7c64 */ panic!("kuna: unstructured goto to label_1022b7c64");
        }
        v4 = *((v37 as i64 + v40) as *mut u8);
        v5 = ESCAPE[v4] as u8;
        v42 = v40 + 1;
        if !(v5 == b'\0') {
          break;
        }
      }
      if v40 != 0 {
        if ((*v17 - v28) as u64) < v40 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,v40,1,1);
          v28 = v17[2];
        }
        memcpy((v17[1] + v28) as *mut (),v37,v40);
        v28 = v28 + v42 + -1;
        v17[2] = v28;
      }
      v37 = (v37 as i64 + v42) as *mut ();
      v41 -= v42;
      if v5 != b'u' { // branch-flip
        if ((*v17 - v28) as u64) < 2 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,2,1,1);
          v28 = v17[2];
        }
        v34 = v17[1];
        *((v34 + v28) as *mut u8) = 0x5c;
        ((v34 + v28) as *mut u8)[1] = v5;
        v28 += 2;
        v17[2] = v28;
      }
      else {
        v6 = HEX_DIGITS[v4 >> 4];
        v7 = HEX_DIGITS[v4 as u64 & 0xf];
        if ((*v17 - v28) as u64) < 6 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,6,1,1);
          v28 = v17[2];
        }
        v2 = (v17[1] + v28) as *mut u32;
        *v2 = v44;
        *(&mut v2[1] as *mut u8) = v6;
        *((v2 as i64 + 5) as *mut u8) = v7;
        v28 += 6;
        v17[2] = v28;
      }
    }
  }
// label_1022b7c64:
  v16 = v22[0];
  v28 = v22[0][2];
  if *v22[0] == v28 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
    v28 = v16[2];
  }
  v17 = v22[0];
  v29 = 0;
  *((v16[1] + v28) as *mut u8) = 0x7d;
  v16[2] = v28 + 1;
  v45 = v1;
  if v1 == &mut v36[v31 * 0x1b] {
    /* kuna: unstructured goto to label_1022b7ca4 */ panic!("kuna: unstructured goto to label_1022b7ca4");
  }
  /* kuna: unstructured goto to label_1022b620c */ panic!("kuna: unstructured goto to label_1022b620c");
// label_1022b7ca4:
  v28 = v22[0][2];
  if *v22[0] == v28 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
    v28 = v17[2];
  }
  v36 = v22[0];
  *((v17[1] + v28) as *mut u8) = 0x5d;
  v17[2] = v28 + 1;
  v28 = v22[0][2];
  if *v22[0] == v28 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
    v28 = v36[2];
  }
  *((v36[1] + v28) as *mut u8) = 0x2c;
  v36[2] = v28 + 1;
  __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs9gzNNEMJy83_12delta_runner(v22,v28,_omittedmessagetool_idserver_idserver_nameinput_schemascorequeryservercontent_,7);
  v36 = v22[0];
  v28 = v22[0][2];
  if *v22[0] == v28 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
    v28 = v36[2];
  }
  v1 = v22[0];
  *((v36[1] + v28) as *mut u8) = 0x3a;
  v36[2] = v28 + 1;
  v31 = __RNvXsu_Cs2MeReHPYDMD_4itoayNtB5_8Unsigned3fmt(v15 - v31,&mut v18);
  v41 = 0x14 - v31;
  v28 = v1[2];
  if v41 <= ((*v1 - v28) as u64) { // branch-flip
    if v31 != 0x14 {
      /* kuna: unstructured goto to label_1022b8488 */ panic!("kuna: unstructured goto to label_1022b8488");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v1,v28,0x14 - v31,1,1);
    v28 = v1[2];
// label_1022b8488:
    memcpy((v1[1] + v28) as *mut (),(&mut v18 as i64 + v31) as *mut (),v41);
  }
  v36 = v22[0];
  v31 = v49;
  v25 = v48;
  v1[2] = v28 + v41;
  v28 = v22[0][2];
  if *v22[0] == v28 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
    v28 = v36[2];
  }
  *((v36[1] + v28) as *mut u8) = 0x2c;
  v36[2] = v28 + 1;
  __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs9gzNNEMJy83_12delta_runner(v22,v28,_messagetool_idserver_idserver_nameinput_schemascorequeryservercontent_,7);
  v36 = v22[0];
  v28 = v22[0][2];
  if *v22[0] == v28 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v28,1,1,1);
    v28 = v36[2];
  }
  *((v36[1] + v28) as *mut u8) = 0x3a;
  v36[2] = v28 + 1;
  __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs9gzNNEMJy83_12delta_runner(v22,v28,v25,v31);
  v36 = v22[0];
  v31 = v22[0][2];
  if *v22[0] == v31 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v22[0],v31,1,1,1);
    v31 = v36[2];
  }
  v41 = v105;
  *((v36[1] + v31) as *mut u8) = 0x7d;
  v36[2] = v31 + 1;
  v26 = v104;
  if v21 == -1 {
// label_1022b884c:
    v18 = v26;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_Tool_metadata_serializes_,0x18,&mut v18,0x10961bcf8,s_10961bdb8);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x3d);
  }
  if v21 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v21,1);
  }
  if 0x8001 <= v41 {
    v31 = v47._0_8_;
    if v47._0_8_ != 0 {
      v31 = v47._0_8_ + -1;
      v47._0_8_ = v31;
      v36 = &mut v46[v31 * 0x1b];
      v97 = v36[0x14];
      v98 = v36[0x15];
      v99 = v36[0x16];
      v100 = v36[0x17];
      v101 = v36[0x18];
      v102 = v36[0x19];
      v103 = v36[0x1a];
      v90 = v36[0xc];
      v91 = v36[0xd];
      v92 = v36[0xe];
      v93 = v36[0xf];
      v94 = v36[0x10];
      v19 = v36[0x11];
      v95 = v36[0x12];
      v96 = v36[0x13];
      v82 = v36[4];
      v83 = v36[5];
      v84 = v36[6];
      v85 = v36[7];
      v86 = v36[8];
      v87 = v36[9];
      v88 = v36[10];
      v89 = v36[0xb];
      v18 = *v36 as *mut u8;
      v80 = v36[1] as *mut i64;
      v81._0_16_ = *(&mut v36[2] as *mut [u8; 16]);
      if v18 != 0x2 as *mut u8 {
        if v81._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81._8_8_,v81._0_8_,1);
        }
        if v83 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v83,1);
        }
        if v86 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v86,1);
        }
        if v89 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90,v89,1);
        }
        if v92 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v93,v92,1);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs9gzNNEMJy83_12delta_runner(&mut v19);
        v31 = v47._0_8_;
      }
    }
    v50 = v15 - v31;
  }
  v36 = v35;
  if v35 == v30 {
    /* kuna: unstructured goto to label_1022b87e4 */ panic!("kuna: unstructured goto to label_1022b87e4");
  }
  /* kuna: unstructured goto to label_1022b604c */ panic!("kuna: unstructured goto to label_1022b604c");
// label_1022b77b4:
  if v40 != 0 {
    if ((*v17 - v28) as u64) < v40 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,v40,1,1);
      v28 = v17[2];
    }
    memcpy((v17[1] + v28) as *mut (),v25,v40);
    v28 = v28 + v42 + -1;
    v17[2] = v28;
  }
  v25 = &mut v25[v42];
  v41 -= v42;
  if v5 != b'u' { // branch-flip
    if ((*v17 - v28) as u64) < 2 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,2,1,1);
      v28 = v17[2];
    }
    v34 = v17[1];
    *((v34 + v28) as *mut u8) = 0x5c;
    ((v34 + v28) as *mut u8)[1] = v5;
    v28 += 2;
    v17[2] = v28;
  }
  else {
    v6 = HEX_DIGITS[v4 >> 4];
    v7 = HEX_DIGITS[v4 as u64 & 0xf];
    if ((*v17 - v28) as u64) < 6 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(v17,v28,6,1,1);
      v28 = v17[2];
    }
    v2 = (v17[1] + v28) as *mut u32;
    *v2 = v44;
    *(&mut v2[1] as *mut u8) = v6;
    *((v2 as i64 + 5) as *mut u8) = v7;
    v28 += 6;
    v17[2] = v28;
  }
  /* kuna: unstructured goto to label_1022b7798 */ panic!("kuna: unstructured goto to label_1022b7798");
}