// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10078f240
// Symbol: __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunkCs8hsSsqM5tuH_9delta_app
// Demangled: <deltadb::storage::backend::SqliteStorageBackend<deltadb::storage::rusqlite_connection::RusqliteConnection>>::next_history_replication_delta_batch_chunk

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunkCs8hsSsqM5tuH_9delta_app(mut a0: *mut i32, mut a1: i64, mut a2: u64, mut a3: *mut i64, mut a4: u64) // return-dupe x10
{
  let mut v1: *mut u64; // x10
  let mut v2: u64; // x23 | x24 | x8
  let mut v3: u64; // x11
  let mut v4: *mut *const (); // stack - 0x1e0 | x25
  let mut v5: *mut (); // stack - 0x2d8 | x1
  let mut v6: [u8; 16]; // q0 | stack - 0x258
  let mut v7: [u8; 16]; // q0 | stack - 0x1fc | stack - 0x200 | stack - 0x204 | stack - 0x208
  let mut v8: u64; // x25
  let mut v9: [u8; 16]; // q0 | stack - 0x1f4 | stack - 0x1f8 | stack - 0x1fc | stack - 0x200 | stack - 0x78 | stack - 0x80 | stack - 0xc0 | stack - 0xc4 | stack - 0xc8 | stack - 0xcc | x8 | x9
  let mut v10: [u8; 16]; // q0 | stack - 0x1f0 | stack - 0x1f4 | stack - 0x1fc | stack - 0xe0
  let mut v11: *mut i32; // stack - 0x2d0 | x22 | x8 | x9
  let mut v12: [u8; 16]; // q0 | q1 | stack - 0x1e4 | stack - 0x1e8 | x1:x0
  let mut v13: [u8; 16]; // q1 | stack - 0x1e4 | stack - 0x1e8
  let mut v14: [u8; 16]; // q0 | stack - 0x1d0
  let mut v15: [u8; 16]; // q0 | stack - 0x1fc | stack - 0x200 | stack - 0x204 | stack - 0x208 | stack - 0xc4 | stack - 0xc8 | stack - 0xcc | stack - 0xd0
  let mut v16: [u8; 16]; // q0 | stack - 0x1ec | stack - 0x1f0 | stack - 0x1f4 | stack - 0x1f8 | stack - 0xb8 | stack - 0xbc | stack - 0xc0 | stack - 0xc4
  let mut v17: [u8; 16]; // q0 | stack - 0xa8 | stack - 0xac | stack - 0xb0
  let mut v18: [u8; 16]; // q0 | stack - 0xa8 | stack - 0xac | stack - 0xb0
  let mut v19: [u8; 16]; // q0 | stack - 0x98 | stack - 0xa0
  let mut v20: [u8; 16]; // stack - 0x148
  let mut v21: i32; // stack - 0x200 | stack - 0x208 | stack - 0xd0 | w8
  let mut v22: i32; // stack - 0x204 | stack - 0x208 | stack - 0xd0 | w8
  let mut v23: i64; // stack - 0x230 | x8
  let mut v24: [u8; 40]; // stack - 0x188
  let mut v25: *mut i64; // stack - 0x1a0 | stack - 0x268 | x9
  let mut v26: *mut i64; // stack - 0x248 | stack - 0x2c8 | x1 | x24 | x26 | x9
  let mut v27: [u8; 16]; // q0 | stack - 0x130 | stack - 0x138 | stack - 0x150 | stack - 0x158 | stack - 0x160 | stack - 0x228 | stack - 0x230 | x0 | x8 | x9
  let mut v28: i64; // stack - 0x138 | x8
  let mut v29: [u8; 40]; // stack - 0x110
  let mut v30: [i64; 5]; // q1 | stack - 0x2a0 | stack - 0x2b0 | stack - 0x2b8 | stack - 0x2c0 | stack - 0xb0 | stack - 0xc0 | x8
  let mut v31: i64; // stack - 0x160 | stack - 0x298 | x9
  let mut v32: *mut i64; // stack - 0x1c0 | stack - 0x248 | stack - 0x260 | x8 | x9
  let mut v33: i32; // stack - 0x1fc | stack - 0x200 | stack - 0xc8
  let mut v34: [u8; 8]; // d0 | stack - 0x204 | stack - 0xe8
  let mut v35: i32; // stack - 0x1f8 | stack - 0xc0 | stack - 0xc4
  let mut v36: *mut i64; // d0 | d1 | stack - 0x1d8 | x8
  let mut v37: [*mut i64; 2]; // stack - 0x1b8 | x0 | x8
  let mut v38: [*mut i64; 2]; // stack - 0x198 | stack - 0x1b8 | x0 | x8
  let mut v39: *mut i64; // stack - 0x270 | x8
  let mut v40: bool; // ov | tmpov
  let mut v41: *mut u64; // x0
  let mut v42: u64; // x0 | x12 | x9
  let mut v43: *mut [u8; 16]; // x0
  let mut v44: *mut *mut i64; // x0
  let mut v45: *mut i64; // stack - 0x248 | x1 | x26 | x8
  let mut v46: *mut i64; // stack - 0x248 | stack - 0x2c8 | x1 | x24 | x26 | x27
  let mut v47: *mut i64; // stack - 0x1a0 | stack - 0x1c0 | stack - 0x208 | stack - 0x260 | stack - 0x268 | stack - 0x80 | x1 | x11 | x22 | x25 | x27 | x8 | x9
  let mut v48: i32; // stack - 0x208 | w8
  let mut v49: u64; // q0 | stack - 0x158 | stack - 0x160 | stack - 0xc8 | x0 | x8
  let mut v50: *mut i32; // x21 | x23 | x8
  let mut v51: i64; // stack - 0x150 | x10 | x12 | x24 | x9
  let mut v52: u64; // x10 | x12 | x9
  let mut v53: i64; // d0 | x12
  let mut v54: *mut i32; // x11 | x14 | x21 | x8
  let mut v55: *mut i32; // x12 | x22 | x23
  let mut v56: *mut i32; // stack - 0x150 | x11 | x12 | x14 | x23
  let mut v57: i64; // d0 | stack - 0x200 | tmp_ldxn | x10 | x11 | x12 | x26 | x8 | x9
  let mut v58: i64; // q0
  let mut v59: i64; // d1
  let mut v60: i64; // q1
  let mut v61: i64; // d2
  let mut v62: i64; // q2
  let mut v63: i64; // d3
  let mut v64: i64; // q3
  let mut v65: u64; // stack - 0x158 | stack - 0x290 | x8
  let mut v66: [u8; 16]; // q0 | stack - 0x150 | stack - 0x288
  let mut v67: u64; // stack - 0x140 | stack - 0x278 | x10
  let mut v68: u64; // stack - 0x240 | stack - 0x258 | x8
  let mut v69: u64; // stack - 0x238 | stack - 0x250 | x10 | x8
  let mut v70: u64; // stack - 0x240 | x8
  let mut v71: u64; // stack - 0x238 | x10
  let mut v72: u64; // stack - 0x228
  let mut v73: [u8; 16]; // q1 | stack - 0x220
  let mut v74: u64; // stack - 0x210 | x8
  let mut v75: i32; // stack - 0x1fc | stack - 0x204 | stack - 0xcc | stack - 0xd0 | w9
  let mut v76: i32; // stack - 0x200 | stack - 0xc8 | stack - 0xcc
  let mut v77: i32; // stack - 0x1fc | stack - 0xc4 | stack - 0xc8
  let mut v78: i32; // stack - 0x1f4 | stack - 0xbc | stack - 0xc0
  let mut v79: i32; // stack - 0x1f0 | stack - 0xbc
  let mut v80: u32; // stack - 0x1ec | stack - 0xb8
  let mut v81: u32; // stack - 0x1e8
  let mut v82: u32; // stack - 0x1e4
  let mut v83: *mut *const (); // q1 | stack - 0x1e0 | x1 | x10 | x25
  let mut v84: u64; // q0 | q1 | stack - 0x1d0
  let mut v85: u64; // stack - 0x1c8 | x11 | x8 | x9
  let mut v86: *mut i64; // stack - 0x1c0 | stack - 0x260 | x1 | x11 | x22 | x9
  let mut v87: u64; // stack - 0x1a8 | x8
  let mut v88: *mut i64; // stack - 0x1a0 | stack - 0x268 | x1 | x8 | x9
  let mut v89: [u8; 16]; // q0 | q1 | stack - 0x128 | stack - 0x148 | stack - 0x150 | stack - 0x158 | stack - 0x220 | x23 | x24 | x8
  let mut v90: u64; // stack - 0x118 | stack - 0x140 | stack - 0x210 | x10 | x8
  let mut v91: u64; // stack - 0x130
  let mut v92: [u8; 16]; // q1 | stack - 0x128
  let mut v93: u64; // stack - 0x118 | x8
  let mut v94: u64; // q0 | stack - 0x1fc | stack - 0xe0
  let mut v95: u64; // stack - 0x1f4 | stack - 0xd8 | x8
  let mut v96: i32; // stack - 0x200 | stack - 0x204 | stack - 0xcc | w9
  let mut v97: i32; // stack - 0x1f8 | stack - 0x1fc | stack - 0xc4
  let mut v98: i32; // stack - 0x1f4 | stack - 0x1f8 | stack - 0xc0
  let mut v99: i32; // stack - 0x1f0 | stack - 0x1f4 | stack - 0xbc
  let mut v100: u32; // stack - 0x1ec | stack - 0xb8
  let mut v101: u32; // stack - 0xb4
  let mut v102: u32; // stack - 0xb0
  let mut v103: u32; // stack - 0xac
  let mut v104: u64; // q1 | stack - 0xa8
  let mut v105: u64; // d1 | stack - 0xa0
  let mut v106: u64; // q1 | stack - 0x98
  let mut v107: u64; // stack - 0x90 | x11 | x8 | x9
  let mut v108: *mut *mut i64; // stack - 0x70 | x10 | x8 | x9
  let mut v109: *mut *const (); // stack - 0x68
  
  v56 = &mut v21;
  if *a3 == 2 {
    if a3[5] == a3[6] {
      a0[2] = -2;
      a0[3] = -1;
      *a0 = -1;
      return;
    }
    __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningCs8hsSsqM5tuH_9delta_app(&mut v21,a1);
    if v21 != -1 {
      /* kuna: unstructured goto to label_10078f3d0 */ panic!("kuna: unstructured goto to label_10078f3d0");
    }
    v46 = CONCAT44(v77,v76) as *mut i64;
    v57 = v46[0xe];
    v4 = a3[3] as *mut *const ();
    v47 = a3[4] as *mut i64;
    v26 = v46;
    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_i64(&mut v22,a3[5],0x10777cf2d,10);
    if v22 != -1 { // branch-flip
      *(&mut a0[4] as *mut u64) = CONCAT44(v99,v98);
      *(&mut a0[6] as *mut u64) = CONCAT44(v101,v100);
      *(&mut a0[8] as *mut u64) = CONCAT44(v103,v102);
      *(&mut a0[10] as *mut u64) = v104;
      v19._8_8_ = v106;
      v19._0_8_ = v105;
      *(&mut a0[0xc] as *mut [u8; 16]) = v19._0_16_;
      *(&mut a0[0x10] as *mut u64) = v107;
      *a0 = v22;
      a0[1] = v96;
      *(&mut a0[2] as *mut u64) = CONCAT44(v97,v33);
    }
    else {
      v88 = CONCAT44(v97,v33) as *mut i64;
      v75 = 0;
      v21 = 1;
      v77 = ((v57 as u64) >> 0x20) as i32;
      v76 = v57 as i32;
      v82 = 0;
      v81 = 1;
      v85 = 1;
      v87 = 1;
      v83 = v4;
      v86 = v47;
      __RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection5query(v27,a1 + 0x88,0x10777cf37,0xdf,&mut v21,4);
      if v27._0_8_ != -1 { // branch-flip
        v66._0_16_ = v89._0_16_;
        v67 = v90;
        v31 = v27._0_8_;
        v65 = v27._8_8_;
        __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_11QueryResult10into_first(v30,&mut v31);
        if 3 <= CONCAT44(v75,v21) {
          if (CONCAT44(v75,v21) != 3 && (CONCAT44(v77,v76) == -1)) {
            v57 = *(CONCAT44(v78,v35) as *mut i64) + -1;
            *(CONCAT44(v78,v35) as *mut i64) = v57;
            if v57 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v35);
            }
          }
          else if CONCAT44(v77,v76) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v78,v35),CONCAT44(v77,v76),1);
          }
        }
        if 3 <= CONCAT44(v82,v81) {
          if (CONCAT44(v82,v81) != 3 && (v83 == 0xffffffffffffffff as *mut *const ())) {
            v57 = *v36;
            *v36 = v57 + -1;
            if v57 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v36);
            }
          }
          else if v83 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v83,1);
          }
        }
        if 3 <= v85 {
          if (v85 != 3 && (v86 == 0xffffffffffffffff as *mut i64)) {
            v57 = *v37[0];
            *v37[0] = v57 + -1;
            if v57 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v37);
            }
          }
          else if v86 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37[0],v86,1);
          }
        }
        if 3 <= v87 {
          if (v87 != 3 && (v88 == 0xffffffffffffffff as *mut i64)) {
            v57 = *v38[0];
            *v38[0] = v57 + -1;
            if v57 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v38);
            }
          }
          else if v88 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38[0],v88,1);
          }
        }
        if v30[0] != -1 { // branch-flip
          v97 = ((v30[1] as u64) >> 0x20) as i32;
          v33 = v30[1] as i32;
          v96 = ((v30[0] as u64) >> 0x20) as i32;
          v22 = v30[0] as i32;
          v101 = SUB164(v30._16_16_,0xc);
          v100 = SUB164(v30._16_16_,8);
          v99 = SUB164(v30._16_16_,4);
          v98 = v30._16_16_ as i32;
          v103 = ((v30[4] as u64) >> 0x20) as u32;
          v102 = v30[4] as u32;
          v12._0_16_ = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxECs8hsSsqM5tuH_9delta_app(v30,0x10777d016,6);
          if SUB168(v12._0_16_,0) & 1 != 0 { // branch-flip
            *a0 = 10;
            *(&mut a0[2] as *mut i64) = SUB168(v12._0_16_,8);
          }
          else {
            __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&mut v21,SUB168(v12._0_16_,8),0x10777cf2d,10);
            if v21 != -1 { // branch-flip
              *(&mut a0[4] as *mut u64) = CONCAT44(v78,v35);
              *(&mut a0[6] as *mut u64) = CONCAT44(v80,v79);
              *(&mut a0[8] as *mut u64) = CONCAT44(v82,v81);
              *(&mut a0[10] as *mut *mut *const ()) = v83;
              v14._8_8_ = v84;
              v14._0_8_ = v36 as u64;
              *(&mut a0[0xc] as *mut [u8; 16]) = v14._0_16_;
              *(&mut a0[0x10] as *mut u64) = v85;
              *a0 = v21;
              a0[1] = v75;
              *(&mut a0[2] as *mut u64) = CONCAT44(v77,v76);
            }
            else {
              v8 = CONCAT44(v77,v76);
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getNtB6_7SqlBlobECs8hsSsqM5tuH_9delta_app(&mut v21,v30,0x10777d01c,6);
              if CONCAT44(v75,v21) != -2 { // branch-flip
                v108 = CONCAT44(v78,v35) as *mut *mut i64;
                v9._8_8_ = CONCAT44(v77,v76);
                v9._0_8_ = CONCAT44(v75,v21);
                if ((v8 != a3[5] || (__RNvMs5_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_7SqlBlob8is_empty(v9) & 1 != 0)) || (0xf4241 <= (__RNvMs5_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_7SqlBlob3len(v9) as u64))) {
// label_10078fda8:
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x25,1) as *mut [u8; 16];
                  if v43 == core::ptr::null_mut__ {
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x25);
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x45); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                  }
                  *v43 = dat_10777d022;
                  *(v43[1] as *mut u64) = dat_10777d032;
                  *(&mut v43[1][8] as *mut u64) = CONCAT35(dat_10777d03f,dat_10777d03a);
                  *(&mut v43[1][0xd] as *mut u64) = CONCAT53(dat_10777d042,dat_10777d03f);
                  *a0 = 2;
                  a0[2] = 0x25;
                  a0[3] = 0;
                  *(&mut a0[4] as *mut *mut [u8; 16]) = v43;
                  a0[6] = 0x25;
                  a0[7] = 0;
                }
                else {
                  v42 = __RNvMs5_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_7SqlBlob3len(v9);
                  v2 = 0;
                  if (a3[5] as u64) <= (a3[6] as u64) {
                    v2 = a3[6] - a3[5];
                  }
                  if v2 < v42 {
                    /* kuna: unstructured goto to label_10078fda8 */ panic!("kuna: unstructured goto to label_10078fda8");
                  }
                  v2 = __RNvMs5_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_7SqlBlob3len(v9) + v8;
                  a3[5] = v2;
                  v42 = a3[2];
                  if v42 == 0 {
// label_100790118:
                    *(&mut a0[2] as *mut [u8; 16]) = v9._0_16_;
                    *(&mut a0[6] as *mut *mut *mut i64) = v108;
                    *a0 = -1;
                    /* kuna: unstructured goto to label_10078fdf0 */ panic!("kuna: unstructured goto to label_10078fdf0");
                  }
                  v1 = (a3[1] + 0x10) as *mut u64;
                  if v42 != 1 { // branch-flip
                    v56 = core::ptr::null_mut__;
                    v52 = v42;
                    loop {
                      v54 = ((v52 >> 1) + v56 as i64) as *mut i32;
                      if v8 <= v1[v54 as i64 * 4] {
                        v54 = v56;
                      }
                      v52 -= v52 >> 1;
                      v56 = v54;
                      if !(1 < v52) {
                        break;
                      }
                    }
                    v55 = core::ptr::null_mut__;
                    if v1[v54 as i64 * 4] < v8 {
                      v54 = (v54 as i64 + 1) as *mut i32;
                    }
                    loop {
                      v56 = ((v42 >> 1) + v55 as i64) as *mut i32;
                      if v2 <= v1[v56 as i64 * 4] {
                        v56 = v55;
                      }
                      v42 -= v42 >> 1;
                      v55 = v56;
                      if !(1 < v42) {
                        break;
                      }
                    }
                    v42 = v1[v56 as i64 * 4];
                  }
                  else {
                    v56 = core::ptr::null_mut__;
                    v42 = *v1;
                    v54 = ((v42 < v8) as u64) as *mut i32;
                  }
                  v55 = v56;
                  if v42 < v2 {
                    v55 = (v56 as i64 + 1) as *mut i32;
                  }
                  if v55 == v54 {
                    /* kuna: unstructured goto to label_100790118 */ panic!("kuna: unstructured goto to label_100790118");
                  }
                  __RNvMs5_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_7SqlBlob11materialize(&mut v21,v9);
                  v52 = v55 as i64 - v54 as i64;
                  if v55 < v54 || (a3[2] as *mut i32) < v55 {
                    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v54,v55,a3[2] as *mut i32,0x109533d08);
// label_1007904a4:
                    __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunks4_0Cs8hsSsqM5tuH_9delta_app(&mut v21);
                    v49 = *(&mut v56[6] as *mut u64);
                    v12._0_16_ = *(&mut v56[8] as *mut [u8; 16]);
                    *(&mut a0[4] as *mut u64) = *(&mut v56[4] as *mut u64);
                    *(&mut a0[6] as *mut u64) = v49;
                    *(&mut a0[8] as *mut [u8; 16]) = v12._0_16_;
                    v49 = *(&mut v56[0xe] as *mut u64);
                    *(&mut a0[0xc] as *mut u64) = *(&mut v56[0xc] as *mut u64);
                    *(&mut a0[0xe] as *mut u64) = v49;
                    *(&mut a0[0x10] as *mut u64) = v85;
                    *(a0 as *mut u64) = CONCAT44(v75,v21);
                    *(&mut a0[2] as *mut u64) = CONCAT44(v77,v76);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection7SqlBlobECs8hsSsqM5tuH_9delta_app(&mut v22);
                    /* kuna: unstructured goto to label_10079004c */ panic!("kuna: unstructured goto to label_10079004c");
                  }
                  v11 = CONCAT44(v78,v35) as *mut i32;
                  if 9 <= v52 { // branch-flip
                    v3 = 8;
                    if v52 & 7 != 0 {
                      v3 = v52 & 7;
                    }
                    v51 = v52 - v3;
                    v47 = (v54 as i64 * 0x20 + a3[1] + 0xa8) as *mut i64;
                    v53 = 0;
                    v58 = 0;
                    v59 = 0;
                    v60 = 0;
                    v61 = 0;
                    v62 = 0;
                    v63 = 0;
                    v64 = 0;
                    v57 = v51;
                    loop {
                      v53 = v47[-0x10] + v53;
                      v58 = v47[-0xc] + v58;
                      v59 = v47[-8] + v59;
                      v60 = v47[-4] + v60;
                      v61 = *v47 + v61;
                      v62 = v47[4] + v62;
                      v63 = v47[8] + v63;
                      v64 = v47[0xc] + v64;
                      v47 = &mut v47[0x20];
                      v57 -= 8;
                      if !(v57 != 0) {
                        break;
                      }
                    }
                    v57 = v63 + v61 + v59 + v53 + v64 + v62 + v60 + v58;
                  }
                  else {
                    v51 = 0;
                    v57 = 0;
                  }
                  v53 = v56 as i64 + (((v42 < v2) as u64 - v51) - v54 as i64);
                  v47 = (v54 as i64 * 0x20 + v51 * 0x20 + a3[1] + 0x28) as *mut i64;
                  loop {
                    v45 = &mut v47[4];
                    v57 = *v47 + v57;
                    v53 -= 1;
                    v47 = v45;
                    if !(v53 != 0) {
                      break;
                    }
                  }
                  __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8hsSsqM5tuH_9delta_app(v27,v57 + v11 as i64,0,1,1);
                  v49 = v27._8_8_;
                  if v27._0_8_ != 1 { // branch-flip
                    v27._8_8_ = v89._0_8_;
                    v27._0_8_ = v49;
                    v20._8_8_ = 0;
                    v20._0_8_ = v89._8_8_;
                    v89._0_16_ = v20._0_16_ << 0x40;
                    if (a3[2] as *mut i32) < v55 {
                      /* kuna: unstructured goto to label_1007904e8 */ panic!("kuna: unstructured goto to label_1007904e8");
                    }
                    v56 = core::ptr::null_mut__;
                    v57 = a3[1];
                    v47 = (v57 + 0x10 + v54 as i64 * 0x20) as *mut i64;
                    a3 = CONCAT44(v77,v76) as *mut i64;
                    v50 = core::ptr::null_mut__;
                    loop {
                      v54 = (*v47 - v8) as *mut i32;
                      v2 = v54 as i64 - v50 as i64;
                      if v54 < v50 || v11 < v54 {
                        __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v50,v54,v11,0x109533cf0);
                        /* kuna: unstructured goto to label_100790440 */ panic!("kuna: unstructured goto to label_100790440");
                      }
                      if ((v27._0_8_ - v56 as i64) as u64) < v2 {
                        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v27,v56,v2,1,1);
                        v56 = v89._0_8_ as *mut i32;
                      }
                      if v54 != v50 {
                        memcpy((v27._8_8_ + v56 as i64) as *mut (),(a3 as i64 + v50 as i64) as *mut (),v2);
                      }
                      v51 = v56 as i64 + v2;
                      v5 = v47[2] as *mut ();
                      v2 = v47[3];
                      v89._0_8_ = v51; // branch-flip
                      if v2 <= ((v27._0_8_ - v51) as u64) {
                        if v2 != 0 {
                          /* kuna: unstructured goto to label_100790300 */ panic!("kuna: unstructured goto to label_100790300");
                        }
                      }
                      else {
                        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v27,v51,v2,1,1);
                        v51 = v89._0_8_;
// label_100790300:
                        memcpy((v27._8_8_ + v51) as *mut (),v5,v2);
                      }
                      v56 = (v51 + v2) as *mut i32;
                      v89._0_8_ = v56 as i64;
                      v47 = &mut v47[4];
                      v50 = v54;
                      if !(v47 != (v57 + 0x10 + v55 as i64 * 0x20) as *mut i64) {
                        break;
                      }
                    }
                    v55 = (v11 as i64 - v54 as i64) as *mut i32;
                    if ((v27._0_8_ - v56 as i64) as *mut i32) < v55 {
                      /* kuna: unstructured goto to label_1007904fc */ panic!("kuna: unstructured goto to label_1007904fc");
                    }
                  }
                  else {
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v27._8_8_,v89._0_8_);
// label_1007904e8:
                    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v54,v55);
// label_1007904fc:
                    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v27,v56,v11 as i64 - v54 as i64,1,1);
                    v56 = v89._0_8_ as *mut i32;
                  }
                  if v11 != v54 {
                    memcpy((v27._8_8_ + v56 as i64) as *mut (),(a3 as i64 + v54 as i64) as *mut (),v55 as u64);
                  }
                  *(&mut a0[2] as *mut [u8; 16]) = v27._0_16_;
                  *(&mut a0[6] as *mut i64) = v56 as i64 + v55 as i64;
                  *a0 = -1;
                  (**((CONCAT44(v75,v21) + 0x20) as *mut *mut *const ()))(CONCAT44(v80,v79),a3,v11);
                }
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection7SqlBlobECs8hsSsqM5tuH_9delta_app(v9);
              }
              else {
                *a0 = 10;
                *(&mut a0[2] as *mut u64) = CONCAT44(v77,v76);
              }
            }
          }
// label_10078fdf0:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs8hsSsqM5tuH_9delta_app(&mut v22);
        }
        else {
          __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunk0Cs8hsSsqM5tuH_9delta_app(&mut v21);
          *(&mut a0[1] as *mut u64) = CONCAT44(v76,v75);
          *(&mut a0[3] as *mut u64) = CONCAT44(v35,v77);
          *(&mut a0[5] as *mut u64) = CONCAT44(v79,v78);
          *(&mut a0[7] as *mut u64) = CONCAT44(v81,v80);
          v12._4_4_ = v82;
          v12._0_4_ = v81;
          v12._8_8_ = v83 as u64;
          *(&mut a0[8] as *mut [u8; 16]) = v12._0_16_;
          *(&mut a0[0xc] as *mut *mut i64) = v36;
          *(&mut a0[0xe] as *mut u64) = v84;
          *(&mut a0[0x10] as *mut u64) = v85;
          *a0 = v21;
        }
      }
      else {
        *a0 = 10;
        *(&mut a0[2] as *mut u64) = v27._8_8_;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs8hsSsqM5tuH_9delta_app(&mut v21,4);
      }
    }
    v57 = *v46;
    *v46 = v57 + -1;
    LORelease();
    if v57 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    v44 = &mut v26;
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v44); // return-dupe
    return;
  }
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningCs8hsSsqM5tuH_9delta_app(&mut v21,a1);
  if v21 != -1 {
// label_10078f3d0:
    *(&mut a0[4] as *mut u64) = CONCAT44(v78,v35);
    *(&mut a0[6] as *mut u64) = CONCAT44(v80,v79);
    *(&mut a0[8] as *mut u64) = CONCAT44(v82,v81);
    *(&mut a0[10] as *mut *mut *const ()) = v83;
    *(&mut a0[0xc] as *mut *mut i64) = v36;
    *(&mut a0[0xe] as *mut u64) = v84;
    *(&mut a0[0x10] as *mut u64) = v85;
    *a0 = v21;
    a0[1] = v75;
    *(&mut a0[2] as *mut u64) = CONCAT44(v77,v76);
    return;
  }
  v39 = CONCAT44(v77,v76) as *mut i64;
  if a3[2] != 1 { // branch-flip
    if *a3 == 1 {
      v32 = a3[1] as *mut i64;
      v47 = &mut a3[6];
      v83 = *v47 as *mut *const ();
      v75 = 0;
      v21 = 1;
      v77 = ((v39[0xe] as u64) >> 0x20) as i32;
      v76 = v39[0xe] as i32;
      v82 = 0;
      v81 = 1;
      v85 = 1;
      v86 = v32;
      __RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection5query(&mut v22,a1 + 0x88,0x10777ccac,0xe7,&mut v21,3);
      if CONCAT44(v96,v22) != -1 { // branch-flip
        __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_11QueryResult10into_first(&mut v28,v29);
        if v28 != -1 {
          v27._8_8_ = v91;
          v27._0_8_ = v28;
          v89._0_16_ = v92._0_16_;
          v90 = v93;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs8hsSsqM5tuH_9delta_app(&mut v21,3);
          v12._0_16_ = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxECs8hsSsqM5tuH_9delta_app(v27,0x10776f7f1 as *mut u8,0xb);
          v45 = SUB168(v12._0_16_,8);
          v46 = v45; // branch-flip
          if SUB168(v12._0_16_,0) & 1 != 0 {
// label_10078f4b8:
            *a0 = 10;
            *(&mut a0[2] as *mut *mut i64) = v46;
          }
          else {
            v26 = v45; // branch-flip
            if 1 <= (v45 as i64) {
              v12._0_16_ = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxECs8hsSsqM5tuH_9delta_app(v27,0x10777b95c,0xe);
              v46 = SUB168(v12._0_16_,8);
              if SUB168(v12._0_16_,0) & 1 != 0 {
                /* kuna: unstructured goto to label_10078f4b8 */ panic!("kuna: unstructured goto to label_10078f4b8");
              }
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEECs8hsSsqM5tuH_9delta_app(&mut v21,v27,0x107774e12,7);
              if CONCAT44(v75,v21) == 2 {
                v49 = CONCAT44(v77,v76);
// label_10078f9a0:
                *a0 = 10;
                *(&mut a0[2] as *mut u64) = v49;
                /* kuna: unstructured goto to label_10079004c */ panic!("kuna: unstructured goto to label_10079004c");
              }
              if CONCAT44(v75,v21) != 1 { // branch-flip
                __RNvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxINtNtCshxvaOLs88l5_5alloc4sync3ArcShEEE5clearCs8hsSsqM5tuH_9delta_app(a4);
                if (v46 as i64) <= 0x23 {
                  /* kuna: unstructured goto to label_10078fe2c */ panic!("kuna: unstructured goto to label_10078fe2c");
                }
                __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getNtB6_7SqlBlobECs8hsSsqM5tuH_9delta_app(&mut v21,v27,0x10776c7de as *mut u8,5);
                v49 = CONCAT44(v77,v76);
                if CONCAT44(v75,v21) == -2 {
                  /* kuna: unstructured goto to label_10078f9a0 */ panic!("kuna: unstructured goto to label_10078f9a0");
                }
                v96 = v75;
                v22 = v21;
                v97 = v77;
                v33 = v76;
                v99 = v78;
                v98 = v35;
                if v45 as i64 + -1 != 0 { // branch-flip
                  a3[2] = 1;
                  a3[3] = v32 as i64;
                  a3[4] = 0;
                  a3[5] = v45 as i64 + -1;
                }
                else {
                  if v32 != a3[7] as *mut i64 { // branch-flip
                    v47 = (v32 as i64 + 1) as *mut i64;
                    if SCARRY8(v32 as i64,1) {
                      /* kuna: unstructured goto to label_1007904a4 */ panic!("kuna: unstructured goto to label_1007904a4");
                    }
                    v57 = 1;
                  }
                  else {
                    v57 = 0;
                    v47 = v32;
                  }
                  *a3 = v57;
                  a3[1] = v47 as i64;
                }
                v15._4_4_ = v75;
                v15._0_4_ = v21;
                v15._8_4_ = v76;
                v15._12_4_ = v77;
                *(&mut a0[2] as *mut [u8; 16]) = v15._0_16_;
                *(&mut a0[6] as *mut u64) = CONCAT44(v78,v35);
                v48 = -1;
              }
              else {
                v75 = v77;
                v21 = v76;
                __RINvMs0_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapxINtNtCshxvaOLs88l5_5alloc4sync3ArcShENtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6retainNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB2t_20SqliteStorageBackendNtNtB2v_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunks6_0ECs8hsSsqM5tuH_9delta_app(a4,&mut v21);
// label_10078fe2c:
                __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE36encoded_history_delta_payload_chunksCs8hsSsqM5tuH_9delta_app(&mut v21,a1,v39[0xe],*v47,v27,a4);
                if v21 == -1 {
                  v108 = CONCAT44(v80,v79) as *mut *mut i64;
                  v9._4_4_ = v77;
                  v9._0_4_ = v76;
                  v9._8_4_ = v35;
                  v9._12_4_ = v78;
                  if v108 != 0x1 as *mut *mut i64 { // branch-flip
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x45,1) as *mut [u8; 16];
                    if v43 == core::ptr::null_mut__ {
                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x45);
                    }
                    *(v43[2] as *mut u64) = dat_10777cdb3;
                    *(&mut v43[2][8] as *mut u64) = dat_10777cdbb;
                    *(v43[3] as *mut u64) = dat_10777cdc3;
                    *(&mut v43[3][8] as *mut u64) = CONCAT35(dat_10777cdd0,dat_10777cdcb);
                    *(&mut v43[3][0xd] as *mut u64) = CONCAT53(dat_10777cdd3,dat_10777cdd0);
                    *v43 = dat_10777cd93;
                    v43[1] = dat_10777cda3;
                    *a0 = 2;
                    a0[2] = 0x45;
                    a0[3] = 0;
                    *(&mut a0[4] as *mut *mut [u8; 16]) = v43;
                    a0[6] = 0x45;
                    a0[7] = 0;
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection7SqlBlobENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v9);
                  }
                  else {
                    if v32 != a3[7] as *mut i64 { // branch-flip
                      v47 = (v32 as i64 + 1) as *mut i64;
                      if SCARRY8(v32 as i64,1) {
                        /* kuna: unstructured goto to label_10079044c */ panic!("kuna: unstructured goto to label_10079044c");
                      }
                      v57 = 1;
                    }
                    else {
                      v57 = 0;
                      v47 = v32;
                    }
                    *a3 = v57;
                    a3[1] = v47 as i64;
                    __RNvMs_NtCshxvaOLs88l5_5alloc3vecINtB4_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection7SqlBlobE6removeCs8hsSsqM5tuH_9delta_app(&mut v21,v9,0,0x109533cc0);
                    v7._4_4_ = v75;
                    v7._0_4_ = v21;
                    v7._8_4_ = v76;
                    v7._12_4_ = v77;
                    *(&mut a0[2] as *mut [u8; 16]) = v7._0_16_;
                    *(&mut a0[6] as *mut u64) = CONCAT44(v78,v35);
                    *a0 = -1;
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection7SqlBlobENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v9);
                  }
                  /* kuna: unstructured goto to label_10078fff0 */ panic!("kuna: unstructured goto to label_10078fff0");
                }
                v98 = v78;
                v100 = v80;
                v99 = v79;
                v96 = v76;
                v22 = v75;
                v97 = v35;
                v33 = v77;
                *(&mut a0[8] as *mut u64) = CONCAT44(v82,v81);
                *(&mut a0[10] as *mut *mut *const ()) = v83;
                *(&mut a0[0xc] as *mut *mut i64) = v36;
                *(&mut a0[0xe] as *mut u64) = v84;
                *(&mut a0[0x10] as *mut u64) = v85;
                *(&mut a0[1] as *mut u64) = CONCAT44(v76,v75);
                *(&mut a0[3] as *mut u64) = CONCAT44(v35,v77);
                v16._4_4_ = v78;
                v16._0_4_ = v35;
                v16._8_4_ = v79;
                v16._12_4_ = v80;
                *(&mut a0[4] as *mut [u8; 16]) = v16._0_16_;
                v48 = v21;
              }
              *a0 = v48;
            }
            else {
              v75 = ((v47 as u64) >> 0x20) as i32;
              v21 = v47 as i32;
              v77 = 1;
              v76 = 0x6d3c348;
              v78 = ((&mut v32 as u64) >> 0x20) as i32;
              v35 = &mut v32 as i32;
              v80 = 1;
              v79 = 0x6d3c348;
              v82 = ((&mut v26 as u64) >> 0x20) as u32;
              v81 = SUB84(&mut v26,0);
              v83 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v34,0x10935a0c2,&mut v21);
              v76 = SUB84(v34._0_8_,4);
              v75 = SUB84(v34._0_8_,0);
              v35 = ((v94 as u64) >> 0x20) as i32;
              v77 = v94 as i32;
              v79 = ((v95 as u64) >> 0x20) as i32;
              v78 = v95 as i32;
              *a0 = 2;
              *(&mut a0[1] as *mut u64) = CONCAT44(v75,v21);
              *(&mut a0[3] as *mut u64) = CONCAT44(v77,v76);
              v10._8_4_ = v78;
              v10._0_8_ = v94;
              v10._12_4_ = v79;
              *(&mut a0[4] as *mut [u8; 16]) = v10._0_16_;
            }
          }
          /* kuna: unstructured goto to label_10079004c */ panic!("kuna: unstructured goto to label_10079004c");
        }
        v9._8_8_ = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt as u64;
        v9._0_8_ = v47 as i64;
        v108 = &mut v32;
        v109 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v33,0x109358f45,v9);
        *(&mut a0[1] as *mut u64) = CONCAT44(v33,v96);
        *(&mut a0[3] as *mut u64) = CONCAT44(v98,v97);
        *(&mut a0[5] as *mut u64) = CONCAT44(v100,v99);
        *(&mut a0[7] as *mut u64) = CONCAT44(v102,v101);
        v18._4_4_ = v103;
        v18._0_4_ = v102;
        v18._8_8_ = v104;
        *(&mut a0[8] as *mut [u8; 16]) = v18._0_16_;
        *(&mut a0[0xc] as *mut u64) = v105;
        *(&mut a0[0xe] as *mut u64) = v106;
        *(&mut a0[0x10] as *mut u64) = v107;
        *a0 = 8;
      }
      else {
        *a0 = 10;
        *(&mut a0[2] as *mut u64) = CONCAT44(v97,v33);
      }
      if 3 <= CONCAT44(v75,v21) {
        if (CONCAT44(v75,v21) != 3 && (CONCAT44(v77,v76) == -1)) {
          v57 = *(CONCAT44(v78,v35) as *mut i64) + -1;
          *(CONCAT44(v78,v35) as *mut i64) = v57;
          if v57 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v35);
          }
        }
        else if CONCAT44(v77,v76) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v78,v35),CONCAT44(v77,v76),1);
        }
      }
      if 3 <= CONCAT44(v82,v81) {
        if (CONCAT44(v82,v81) != 3 && (v83 == 0xffffffffffffffff as *mut *const ())) {
          v57 = *v36;
          *v36 = v57 + -1;
          if v57 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v36);
          }
        }
        else if v83 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v83,1);
        }
      }
      if 3 <= v85 {
        if (v85 != 3 && (v86 == 0xffffffffffffffff as *mut i64)) {
          v57 = *v37[0];
          *v37[0] = v57 + -1;
          if v57 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v37);
            v57 = *v39;
            *v39 = v57 + -1;
            LORelease();
            if v57 != 1 {
              return;
            }
            DataMemoryBarrier(2,1); // return-dupe
            v44 = &mut v39;
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v44);
            return;
          }
        }
        else if v86 != core::ptr::null_mut__ {
          v38[0] = v37[0];
          v47 = v86;
          /* kuna: unstructured goto to label_10078f938 */ panic!("kuna: unstructured goto to label_10078f938");
        }
      }
      /* kuna: unstructured goto to label_100790054 */ panic!("kuna: unstructured goto to label_100790054");
    }
    a0[2] = -2;
    a0[3] = -1;
// label_10078f5a0:
    *a0 = -1;
    v57 = *v39;
    *v39 = v57 + -1;
    LORelease();
    if v57 != 1 {
      return;
    }
  }
  else {
    v47 = a3[4] as *mut i64;
    if a3[5] <= (v47 as i64) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,1) as *mut u64;
      if v41 != core::ptr::null_mut__ {
        *v41 = dat_10777cdd8;
        v41[1] = dat_10777cde0;
        v41[2] = dat_10777cde8;
        v41[3] = dat_10777cdf0;
        *(&mut v41[4] as *mut [u8; 16]) = dat_10777cdf8;
        v41[6] = dat_10777ce08;
        v41[7] = dat_10777ce10;
        *a0 = 2;
        a0[2] = 0x40;
        a0[3] = 0;
        *(&mut a0[4] as *mut *mut u64) = v41;
        a0[6] = 0x40;
        a0[7] = 0;
        v57 = *v39;
        *v39 = v57 + -1;
        LORelease();
        if v57 != 1 {
          return;
        }
        DataMemoryBarrier(2,1);
        v44 = &mut v39;
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v44);
        return;
      }
// label_100790440:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x40);
// label_10079044c:
      __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunks4_0Cs8hsSsqM5tuH_9delta_app(&mut v21);
      v49 = *(&mut v56[6] as *mut u64);
      v12._0_16_ = *(&mut v56[8] as *mut [u8; 16]);
      *(&mut a0[4] as *mut u64) = *(&mut v56[4] as *mut u64);
      *(&mut a0[6] as *mut u64) = v49;
      *(&mut a0[8] as *mut [u8; 16]) = v12._0_16_;
      v49 = *(&mut v56[0xe] as *mut u64);
      *(&mut a0[0xc] as *mut u64) = *(&mut v56[0xc] as *mut u64);
      *(&mut a0[0xe] as *mut u64) = v49;
      *(&mut a0[0x10] as *mut u64) = v85;
      *(a0 as *mut u64) = CONCAT44(v75,v21);
      *(&mut a0[2] as *mut u64) = CONCAT44(v77,v76);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection7SqlBlobENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v9);
// label_10078fff0:
      if v9._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._8_8_,v9._0_8_ * 0x18,8);
      }
// label_10079004c:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs8hsSsqM5tuH_9delta_app(v27);
    }
    else {
      v83 = a3[6] as *mut *const ();
      v86 = a3[3] as *mut i64;
      v75 = 0;
      v21 = 1;
      v77 = ((v39[0xe] as u64) >> 0x20) as i32;
      v76 = v39[0xe] as i32;
      v82 = 0;
      v81 = 1;
      v85 = 1;
      v87 = 1;
      v25 = v47;
      v88 = v47;
      __RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection5query(&mut v22,a1 + 0x88,0x10777ce18,0x115,&mut v21,4);
      if CONCAT44(v96,v22) != -1 { // branch-flip
        __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_11QueryResult10into_first(&mut v23,v24);
        v9._8_8_ = &mut a3[3] as u64;
        v9._0_8_ = &mut a3[6] as i64;
        v108 = &mut v25;
        if v23 != -1 { // branch-flip
          v27._8_8_ = v72;
          v27._0_8_ = v23;
          v89._0_16_ = v73._0_16_;
          v90 = v74;
          __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getNtB6_7SqlBlobECs8hsSsqM5tuH_9delta_app(&mut v26,&mut v23,0x10778ce78,4);
          if v26 != 0xfffffffffffffffe as *mut i64 {
            v32 = v26;
            v68 = v70;
            v69 = v71;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs8hsSsqM5tuH_9delta_app(v27);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs8hsSsqM5tuH_9delta_app(&mut v21,4);
            v57 = a3[4];
            a3[4] = v57 + 1;
            if v57 + 1 == a3[5] {
              v57 = a3[3];
              a3[2] = 0;
              if v57 != a3[7] { // branch-flip
                v40 = SCARRY8(v57,1);
                v57 += 1;
                if v40 {
                  __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunks4_0Cs8hsSsqM5tuH_9delta_app(&mut v21);
                  v13._4_4_ = v82;
                  v13._0_4_ = v81;
                  v13._8_8_ = v83 as u64;
                  *(&mut a0[4] as *mut u64) = CONCAT44(v78,v35);
                  *(&mut a0[6] as *mut u64) = CONCAT44(v80,v79);
                  *(&mut a0[8] as *mut [u8; 16]) = v13._0_16_;
                  *(&mut a0[0xc] as *mut *mut i64) = v36;
                  *(&mut a0[0xe] as *mut u64) = v84;
                  *(&mut a0[0x10] as *mut u64) = v85;
                  *(a0 as *mut u64) = CONCAT44(v75,v21);
                  *(&mut a0[2] as *mut u64) = CONCAT44(v77,v76);
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection7SqlBlobECs8hsSsqM5tuH_9delta_app(&mut v32);
                  v57 = *v39;
                  *v39 = v57 + -1;
                  LORelease();
                  if v57 != 1 {
                    return;
                  }
                  DataMemoryBarrier(2,1);
                  v44 = &mut v39;
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v44);
                  return;
                }
                v51 = 1;
              }
              else {
                v51 = 0;
              }
              *a3 = v51;
              a3[1] = v57;
            }
            v6._8_8_ = v68;
            v6._0_8_ = v32 as u64;
            *(&mut a0[2] as *mut [u8; 16]) = v6._0_16_;
            *(&mut a0[6] as *mut u64) = v69;
            /* kuna: unstructured goto to label_10078f5a0 */ panic!("kuna: unstructured goto to label_10078f5a0");
          }
          *a0 = 10;
          *(&mut a0[2] as *mut u64) = v70;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs8hsSsqM5tuH_9delta_app(v27);
        }
        else {
          __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunks3_0Cs8hsSsqM5tuH_9delta_app(&mut v22,v9);
          *(&mut a0[1] as *mut u64) = CONCAT44(v33,v96);
          *(&mut a0[3] as *mut u64) = CONCAT44(v98,v97);
          *(&mut a0[5] as *mut u64) = CONCAT44(v100,v99);
          *(&mut a0[7] as *mut u64) = CONCAT44(v102,v101);
          v17._4_4_ = v103;
          v17._0_4_ = v102;
          v17._8_8_ = v104;
          *(&mut a0[8] as *mut [u8; 16]) = v17._0_16_;
          *(&mut a0[0xc] as *mut u64) = v105;
          *(&mut a0[0xe] as *mut u64) = v106;
          *(&mut a0[0x10] as *mut u64) = v107;
          *a0 = v22;
        }
      }
      else {
        *a0 = 10;
        *(&mut a0[2] as *mut u64) = CONCAT44(v97,v33);
      }
      if 3 <= CONCAT44(v75,v21) {
        if (CONCAT44(v75,v21) != 3 && (CONCAT44(v77,v76) == -1)) {
          v57 = *(CONCAT44(v78,v35) as *mut i64) + -1;
          *(CONCAT44(v78,v35) as *mut i64) = v57;
          if v57 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v35);
          }
        }
        else if CONCAT44(v77,v76) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v78,v35),CONCAT44(v77,v76),1);
        }
      }
      if 3 <= CONCAT44(v82,v81) {
        if (CONCAT44(v82,v81) != 3 && (v83 == 0xffffffffffffffff as *mut *const ())) {
          v57 = *v36;
          *v36 = v57 + -1;
          if v57 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v36);
          }
        }
        else if v83 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v83,1);
        }
      }
      if 3 <= v85 {
        if (v85 != 3 && (v86 == 0xffffffffffffffff as *mut i64)) {
          v57 = *v37[0];
          *v37[0] = v57 + -1;
          if v57 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v37);
          }
        }
        else if v86 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37[0],v86,1);
        }
      }
      if 3 <= v87 {
        if (v87 != 3 && (v88 == 0xffffffffffffffff as *mut i64)) {
          v57 = *v38[0];
          *v38[0] = v57 + -1;
          if v57 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v38);
            v57 = *v39;
            *v39 = v57 + -1;
            LORelease();
            if v57 != 1 {
              return;
            }
            DataMemoryBarrier(2,1);
            v44 = &mut v39;
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v44);
            return;
          }
        }
        else if v88 != core::ptr::null_mut__ {
          v47 = v88;
// label_10078f938:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38[0],v47,1);
          v57 = *v39;
          *v39 = v57 + -1;
          LORelease();
          if v57 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          v44 = &mut v39;
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v44);
          return;
        }
      }
    }
// label_100790054:
    v57 = *v39;
    *v39 = v57 + -1;
    LORelease();
    if v57 != 1 {
      return;
    }
  }
  DataMemoryBarrier(2,1);
  v44 = &mut v39;
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v44);
  return;
}