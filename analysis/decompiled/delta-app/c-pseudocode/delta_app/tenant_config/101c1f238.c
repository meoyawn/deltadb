// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::tenant_config::initialize
// Address: 0x101c1f238; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize(void)
{
  long v1; // stack - 0x360 | x1
  long v2; // stack - 0x240 | x19
  long v3; // stack - 0x138 | x8
  unsigned long v4; // d0 | stack - 0x298 | stack - 0x88
  long v5; // stack - 0x138 | stack - 0x348 | x8
  unsigned long v6; // stack - 0x238 | stack - 0x358 | x0 | x20
  unsigned long v7; // x0 | x19
  unsigned __int128 v8; // x1:x0
  unsigned long v9; // stack - 0x358 | x0 | x20
  unsigned long v10; // stack - 0x350 | x1
  unsigned long v11; // stack - 0x130 | stack - 0x340 | x19
  unsigned long v12; // d0 | stack - 0x128 | stack - 0x338
  unsigned long v13; // q0 | stack - 0x120 | stack - 0x330
  unsigned long v14; // d1 | stack - 0x118 | stack - 0x328
  unsigned long v15; // q1 | stack - 0x110 | stack - 0x320
  unsigned long v16; // d0 | stack - 0x2f8 | stack - 0xe8
  unsigned long v17; // q0 | stack - 0x2f0 | stack - 0xe0
  unsigned long v18; // d1 | stack - 0x2e8 | stack - 0xd8
  unsigned long v19; // q1 | stack - 0x2e0 | stack - 0xd0
  unsigned long v20; // d0 | stack - 0x2d8 | stack - 0xc8
  unsigned long v21; // q0 | stack - 0x2d0 | stack - 0xc0
  unsigned long v22; // d1 | stack - 0x2c8 | stack - 0xb8
  unsigned long v23; // q1 | stack - 0x2c0 | stack - 0xb0
  unsigned long v24; // d0 | stack - 0x2b8 | stack - 0xa8
  unsigned long v25; // q0 | stack - 0x2b0 | stack - 0xa0
  unsigned long v26; // d1 | stack - 0x2a8 | stack - 0x98
  unsigned long v27; // q1 | stack - 0x2a0 | stack - 0x90
  unsigned long v28; // q0 | stack - 0x290 | stack - 0x80
  unsigned long v29; // d1 | stack - 0x288 | stack - 0x78
  unsigned long v30; // q1 | stack - 0x280 | stack - 0x70
  unsigned long v31; // d0 | stack - 0x278 | stack - 0x68
  unsigned long v32; // q0 | stack - 0x270 | stack - 0x60
  unsigned long v33; // d1 | stack - 0x268 | stack - 0x58
  unsigned long v34; // q1 | stack - 0x260 | stack - 0x50
  unsigned long v35; // d0 | stack - 0x258 | stack - 0x48
  unsigned long v36; // q0 | stack - 0x250 | stack - 0x40
  unsigned long v37; // stack - 0x248 | stack - 0x38 | x10
  unsigned long v38; // d0 | stack - 0x130 | stack - 0x238 | x20
  unsigned long v39; // q0 | stack - 0x128 | stack - 0x230 | x1
  unsigned long v40; // d0 | stack - 0x120 | stack - 0x228
  unsigned long v41; // q0 | stack - 0x118 | stack - 0x220
  unsigned long v42; // d0 | stack - 0x110 | stack - 0x218
  unsigned long v43; // q0 | stack - 0x108 | stack - 0x210
  unsigned long v44; // d0 | stack - 0x1f8 | stack - 0xf0
  unsigned long v45; // q0 | stack - 0x1f0 | stack - 0xe8
  unsigned long v46; // d0 | stack - 0x1e8 | stack - 0xe0
  unsigned long v47; // q0 | stack - 0x1e0 | stack - 0xd8
  unsigned long v48; // d0 | stack - 0x1d8 | stack - 0xd0
  unsigned long v49; // q0 | stack - 0x1d0 | stack - 0xc8
  unsigned long v50; // d0 | stack - 0x1c8 | stack - 0xc0
  unsigned long v51; // q0 | stack - 0x1c0 | stack - 0xb8
  unsigned long v52; // d0 | stack - 0x1b8 | stack - 0xb0
  unsigned long v53; // q0 | stack - 0x1b0 | stack - 0xa8
  unsigned long v54; // d0 | stack - 0x1a8 | stack - 0xa0
  unsigned long v55; // q0 | stack - 0x1a0 | stack - 0x98
  unsigned long v56; // d0 | stack - 0x198 | stack - 0x90
  unsigned long v57; // q0 | stack - 0x190 | stack - 0x88
  unsigned long v58; // d0 | stack - 0x188 | stack - 0x80
  unsigned long v59; // q0 | stack - 0x180 | stack - 0x78
  unsigned long v60; // d0 | stack - 0x178 | stack - 0x70
  unsigned long v61; // q0 | stack - 0x170 | stack - 0x68
  unsigned long v62; // d0 | stack - 0x168 | stack - 0x60
  unsigned long v63; // q0 | stack - 0x160 | stack - 0x58
  unsigned long v64; // d0 | stack - 0x158 | stack - 0x50
  unsigned long v65; // q0 | stack - 0x150 | stack - 0x48
  unsigned long v66; // d0 | stack - 0x148 | stack - 0x40
  unsigned long v67; // q0 | stack - 0x140 | stack - 0x38
  unsigned long v68; // d0 | stack - 0x130 | x0 | x19
  unsigned long v69; // d0 | q0 | stack - 0x128
  unsigned long v70; // d0 | q0 | stack - 0x120
  unsigned long v71; // d1 | q0 | stack - 0x118
  unsigned long v72; // d0 | q1 | stack - 0x110
  unsigned long v73; // q0 | stack - 0x108
  unsigned long v74; // d0 | stack - 0xf0
  unsigned long v75; // d0 | q0 | stack - 0xe8
  unsigned long v76; // d0 | q0 | stack - 0xe0
  unsigned long v77; // d1 | q0 | stack - 0xd8
  unsigned long v78; // d0 | q1 | stack - 0xd0
  unsigned long v79; // d0 | q0 | stack - 0xc8
  unsigned long v80; // d0 | q0 | stack - 0xc0
  unsigned long v81; // d1 | q0 | stack - 0xb8
  unsigned long v82; // d0 | q1 | stack - 0xb0
  unsigned long v83; // d0 | q0 | stack - 0xa8
  unsigned long v84; // d0 | q0 | stack - 0xa0
  unsigned long v85; // d1 | q0 | stack - 0x98
  unsigned long v86; // d0 | q1 | stack - 0x90
  unsigned long v87; // d0 | q0 | stack - 0x88
  unsigned long v88; // d0 | q0 | stack - 0x80
  unsigned long v89; // d1 | q0 | stack - 0x78
  unsigned long v90; // d0 | q1 | stack - 0x70
  unsigned long v91; // d0 | q0 | stack - 0x68
  unsigned long v92; // d0 | q0 | stack - 0x60
  unsigned long v93; // d1 | q0 | stack - 0x58
  unsigned long v94; // d0 | q1 | stack - 0x50
  unsigned long v95; // d0 | q0 | stack - 0x48
  unsigned long v96; // d0 | q0 | stack - 0x40
  unsigned long v97; // q0 | stack - 0x38 | x10
  
  __RNvCs1aoB3gXmycE_4dirs8home_dir(&v2);
  if (v2 == -1) {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v3);
    v6 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsf6Ugp14WWaS_9delta_app("cannot find home directory for tenant configuration.config/delta/tenant",0x33,&v3);
    return v6;
  }
  v6 = v38;
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v1,v38,v39,".config/delta/tenant",0x14);
  if (v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2,1);
  v6 = v9;
  __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config14load_from_path(&v3,v9,v10);
  if (v3 == -2) {
label_101c1f494:
    if (!v1)
      return v68;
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
  if (v3 != -1) {
    v8 = __RNvCslNj21SK8CUd_21delta_release_channel12set_site_url(&v4);
    if (SUB168(v8,0)) {
      v7 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsf6Ugp14WWaS_9delta_app(SUB168(v8,0),SUB168(v8,8));
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsf6Ugp14WWaS_9delta_app13tenant_config19TenantConfigurationEEB11_(&v5);
      v68 = v7;
      goto label_101c1f494;
    }
  }
  memcpy(&v3,&v5,0x108);
  if (dat_1099eb3a0) { // branch-flip
    __RINvMNtNtCs82bWklYMk3w_3std4sync9once_lockINtB3_8OnceLockINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCsf6Ugp14WWaS_9delta_app13tenant_config19TenantConfigurationEE10initializeNCINvB2_11get_or_initNCNvB2_10try_insert0E0zEB1z_(0x1099eb3a0,&v3);
    if (v3 == -2) goto label_101c1f364;
label_101c1f3e0:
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
    v68 = __RNCNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize0B5_(&v2);
    v6 = v9;
  }
  else {
    if (v3 != -2) goto label_101c1f3e0;
label_101c1f364:
    v68 = 0;
    v6 = v9;
  }
  if (!v1)
    return v68;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v1,1);
  return v68;
}
