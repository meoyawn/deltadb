// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::tenant_config::initialize
// Address: 0x101c1f238; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize() -> u64
{
  let mut v1: i64; // stack - 0x360 | x1
  let mut v2: i64; // stack - 0x240 | x19
  let mut v3: i64; // stack - 0x138 | x8
  let mut v4: u64; // d0 | stack - 0x298 | stack - 0x88
  let mut v5: i64; // stack - 0x138 | stack - 0x348 | x8
  let mut v6: u64; // stack - 0x238 | stack - 0x358 | x0 | x20
  let mut v7: u64; // x0 | x19
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: u64; // stack - 0x358 | x0 | x20
  let mut v10: u64; // stack - 0x350 | x1
  let mut v11: u64; // stack - 0x130 | stack - 0x340 | x19
  let mut v12: u64; // d0 | stack - 0x128 | stack - 0x338
  let mut v13: u64; // q0 | stack - 0x120 | stack - 0x330
  let mut v14: u64; // d1 | stack - 0x118 | stack - 0x328
  let mut v15: u64; // q1 | stack - 0x110 | stack - 0x320
  let mut v16: u64; // d0 | stack - 0x2f8 | stack - 0xe8
  let mut v17: u64; // q0 | stack - 0x2f0 | stack - 0xe0
  let mut v18: u64; // d1 | stack - 0x2e8 | stack - 0xd8
  let mut v19: u64; // q1 | stack - 0x2e0 | stack - 0xd0
  let mut v20: u64; // d0 | stack - 0x2d8 | stack - 0xc8
  let mut v21: u64; // q0 | stack - 0x2d0 | stack - 0xc0
  let mut v22: u64; // d1 | stack - 0x2c8 | stack - 0xb8
  let mut v23: u64; // q1 | stack - 0x2c0 | stack - 0xb0
  let mut v24: u64; // d0 | stack - 0x2b8 | stack - 0xa8
  let mut v25: u64; // q0 | stack - 0x2b0 | stack - 0xa0
  let mut v26: u64; // d1 | stack - 0x2a8 | stack - 0x98
  let mut v27: u64; // q1 | stack - 0x2a0 | stack - 0x90
  let mut v28: u64; // q0 | stack - 0x290 | stack - 0x80
  let mut v29: u64; // d1 | stack - 0x288 | stack - 0x78
  let mut v30: u64; // q1 | stack - 0x280 | stack - 0x70
  let mut v31: u64; // d0 | stack - 0x278 | stack - 0x68
  let mut v32: u64; // q0 | stack - 0x270 | stack - 0x60
  let mut v33: u64; // d1 | stack - 0x268 | stack - 0x58
  let mut v34: u64; // q1 | stack - 0x260 | stack - 0x50
  let mut v35: u64; // d0 | stack - 0x258 | stack - 0x48
  let mut v36: u64; // q0 | stack - 0x250 | stack - 0x40
  let mut v37: u64; // stack - 0x248 | stack - 0x38 | x10
  let mut v38: u64; // d0 | stack - 0x130 | stack - 0x238 | x20
  let mut v39: u64; // q0 | stack - 0x128 | stack - 0x230 | x1
  let mut v40: u64; // d0 | stack - 0x120 | stack - 0x228
  let mut v41: u64; // q0 | stack - 0x118 | stack - 0x220
  let mut v42: u64; // d0 | stack - 0x110 | stack - 0x218
  let mut v43: u64; // q0 | stack - 0x108 | stack - 0x210
  let mut v44: u64; // d0 | stack - 0x1f8 | stack - 0xf0
  let mut v45: u64; // q0 | stack - 0x1f0 | stack - 0xe8
  let mut v46: u64; // d0 | stack - 0x1e8 | stack - 0xe0
  let mut v47: u64; // q0 | stack - 0x1e0 | stack - 0xd8
  let mut v48: u64; // d0 | stack - 0x1d8 | stack - 0xd0
  let mut v49: u64; // q0 | stack - 0x1d0 | stack - 0xc8
  let mut v50: u64; // d0 | stack - 0x1c8 | stack - 0xc0
  let mut v51: u64; // q0 | stack - 0x1c0 | stack - 0xb8
  let mut v52: u64; // d0 | stack - 0x1b8 | stack - 0xb0
  let mut v53: u64; // q0 | stack - 0x1b0 | stack - 0xa8
  let mut v54: u64; // d0 | stack - 0x1a8 | stack - 0xa0
  let mut v55: u64; // q0 | stack - 0x1a0 | stack - 0x98
  let mut v56: u64; // d0 | stack - 0x198 | stack - 0x90
  let mut v57: u64; // q0 | stack - 0x190 | stack - 0x88
  let mut v58: u64; // d0 | stack - 0x188 | stack - 0x80
  let mut v59: u64; // q0 | stack - 0x180 | stack - 0x78
  let mut v60: u64; // d0 | stack - 0x178 | stack - 0x70
  let mut v61: u64; // q0 | stack - 0x170 | stack - 0x68
  let mut v62: u64; // d0 | stack - 0x168 | stack - 0x60
  let mut v63: u64; // q0 | stack - 0x160 | stack - 0x58
  let mut v64: u64; // d0 | stack - 0x158 | stack - 0x50
  let mut v65: u64; // q0 | stack - 0x150 | stack - 0x48
  let mut v66: u64; // d0 | stack - 0x148 | stack - 0x40
  let mut v67: u64; // q0 | stack - 0x140 | stack - 0x38
  let mut v68: u64; // d0 | stack - 0x130 | x0 | x19
  let mut v69: u64; // d0 | q0 | stack - 0x128
  let mut v70: u64; // d0 | q0 | stack - 0x120
  let mut v71: u64; // d1 | q0 | stack - 0x118
  let mut v72: u64; // d0 | q1 | stack - 0x110
  let mut v73: u64; // q0 | stack - 0x108
  let mut v74: u64; // d0 | stack - 0xf0
  let mut v75: u64; // d0 | q0 | stack - 0xe8
  let mut v76: u64; // d0 | q0 | stack - 0xe0
  let mut v77: u64; // d1 | q0 | stack - 0xd8
  let mut v78: u64; // d0 | q1 | stack - 0xd0
  let mut v79: u64; // d0 | q0 | stack - 0xc8
  let mut v80: u64; // d0 | q0 | stack - 0xc0
  let mut v81: u64; // d1 | q0 | stack - 0xb8
  let mut v82: u64; // d0 | q1 | stack - 0xb0
  let mut v83: u64; // d0 | q0 | stack - 0xa8
  let mut v84: u64; // d0 | q0 | stack - 0xa0
  let mut v85: u64; // d1 | q0 | stack - 0x98
  let mut v86: u64; // d0 | q1 | stack - 0x90
  let mut v87: u64; // d0 | q0 | stack - 0x88
  let mut v88: u64; // d0 | q0 | stack - 0x80
  let mut v89: u64; // d1 | q0 | stack - 0x78
  let mut v90: u64; // d0 | q1 | stack - 0x70
  let mut v91: u64; // d0 | q0 | stack - 0x68
  let mut v92: u64; // d0 | q0 | stack - 0x60
  let mut v93: u64; // d1 | q0 | stack - 0x58
  let mut v94: u64; // d0 | q1 | stack - 0x50
  let mut v95: u64; // d0 | q0 | stack - 0x48
  let mut v96: u64; // d0 | q0 | stack - 0x40
  let mut v97: u64; // q0 | stack - 0x38 | x10
  
  __RNvCs1aoB3gXmycE_4dirs8home_dir(&mut v2);
  if v2 == -1 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v3);
    v6 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsf6Ugp14WWaS_9delta_app(_cannot_find_home_directory_for_tenant_configuration_config_delta_tenant_,0x33,&mut v3);
    return v6;
  }
  v6 = v38;
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v1,v38,v39,__config_delta_tenant_,0x14);
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2,1);
  }
  v6 = v9;
  __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config14load_from_path(&mut v3,v9,v10);
  if v3 == -2 {
// label_101c1f494:
    if v1 == 0 {
      return v68;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v1,1); // return-dupe
    return v68;
  }
  v31 = v91;
  v32 = v92;
  v33 = v93;
  v34 = v94;
  v35 = v95;
  v36 = v96;
  v37 = v97;
  v24 = v83;
  v25 = v84;
  v26 = v85;
  v27 = v86;
  v4 = v87;
  v28 = v88;
  v29 = v89;
  v30 = v90;
  v16 = v75;
  v17 = v76;
  v18 = v77;
  v19 = v78;
  v20 = v79;
  v21 = v80;
  v22 = v81;
  v23 = v82;
  v12 = v69;
  v13 = v70;
  v14 = v71;
  v15 = v72;
  v5 = v3;
  v11 = v68;
  if v3 != -1 {
    v8 = __RNvCslNj21SK8CUd_21delta_release_channel12set_site_url(&mut v4);
    if SUB168(v8,0) != 0 {
      v7 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsf6Ugp14WWaS_9delta_app(SUB168(v8,0),SUB168(v8,8));
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsf6Ugp14WWaS_9delta_app13tenant_config19TenantConfigurationEEB11_(&mut v5);
      v68 = v7;
      /* kuna: unstructured goto to label_101c1f494 */ panic!("kuna: unstructured goto to label_101c1f494");
    }
  }
  memcpy(&mut v3,&mut v5,0x108);
  if dat_1099eb3a0 != 0 { // branch-flip
    __RINvMNtNtCs82bWklYMk3w_3std4sync9once_lockINtB3_8OnceLockINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCsf6Ugp14WWaS_9delta_app13tenant_config19TenantConfigurationEE10initializeNCINvB2_11get_or_initNCNvB2_10try_insert0E0zEB1z_(0x1099eb3a0,&mut v3);
    if v3 == -2 {
      /* kuna: unstructured goto to label_101c1f364 */ panic!("kuna: unstructured goto to label_101c1f364");
    }
// label_101c1f3e0:
    v60 = v90;
    v61 = v91;
    v62 = v92;
    v63 = v93;
    v64 = v94;
    v65 = v95;
    v66 = v96;
    v67 = v97;
    v52 = v82;
    v53 = v83;
    v54 = v84;
    v55 = v85;
    v56 = v86;
    v57 = v87;
    v58 = v88;
    v59 = v89;
    v44 = v74;
    v45 = v75;
    v46 = v76;
    v47 = v77;
    v48 = v78;
    v49 = v79;
    v50 = v80;
    v51 = v81;
    v38 = v68;
    v39 = v69;
    v40 = v70;
    v41 = v71;
    v42 = v72;
    v43 = v73;
    v68 = __RNCNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize0B5_(&mut v2);
    v6 = v9;
  }
  else {
    if v3 != -2 {
      /* kuna: unstructured goto to label_101c1f3e0 */ panic!("kuna: unstructured goto to label_101c1f3e0");
    }
// label_101c1f364:
    v68 = 0;
    v6 = v9;
  }
  if v1 == 0 {
    return v68;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v1,1);
  return v68;
}
