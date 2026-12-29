// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::skills_settings::SkillsSettingsPage>::new
// Address: 0x1010b0d0c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app15skills_settingsNtB2_18SkillsSettingsPage3new(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: *mut [u8; 16], mut a4: u64, mut a5: u64, mut a6: u64)
{
  let mut v1: [u8; 24]; // stack - 0x360
  let mut v2: u64; // d0 | stack - 0xd8
  let mut v3: *mut struct_12; // x0 | x25
  let mut v4: [u8; 16]; // x1:x0
  let mut v5: u64; // stack - 0x348
  let mut v6: u64; // stack - 0x330
  let mut v7: u64; // stack - 0x318
  let mut v8: u64; // stack - 0x310
  let mut v9: u64; // stack - 0x308
  let mut v10: u64; // stack - 0x300
  let mut v11: u64; // stack - 0x2f8
  let mut v12: u64; // stack - 0x2f0
  let mut v13: u64; // d0 | stack - 0x2e8 | stack - 0xd8
  let mut v14: u64; // q0 | stack - 0x2e0 | stack - 0xd0
  let mut v15: u64; // d1 | stack - 0x2d8 | stack - 0xc8
  let mut v16: u64; // q1 | stack - 0x2d0 | stack - 0xc0
  let mut v17: u64; // d0 | stack - 0x2c8 | stack - 0xb8
  let mut v18: u64; // q0 | stack - 0x2c0 | stack - 0xb0
  let mut v19: u64; // d1 | stack - 0x2b8 | stack - 0xa8
  let mut v20: u64; // q1 | stack - 0x2b0 | stack - 0xa0
  let mut v21: u64; // d0 | stack - 0x2a8 | stack - 0x98
  let mut v22: u64; // q0 | stack - 0x2a0
  let mut v23: u64; // d1 | stack - 0x298 | stack - 0x88
  let mut v24: u64; // q1 | stack - 0x290
  let mut v25: u64; // d0 | stack - 0x288 | stack - 0x78
  let mut v26: u64; // q0 | stack - 0x280 | stack - 0x70
  let mut v27: u64; // stack - 0x278 | stack - 0x68 | x9
  let mut v28: u8; // stack - 0x270
  let mut v29: u64; // stack - 0x268
  let mut v30: u64; // stack - 0x250
  let mut v31: u8; // stack - 0x220
  let mut v32: u32; // stack - 0x210
  let mut v33: u8; // stack - 0x1f0
  let mut v34: u64; // stack - 0x1e8 | x0 | x24
  let mut v35: u64; // stack - 0x1e0 | x1 | x23
  let mut v36: [u8; 16]; // q1 | ram 0x10956fc90 | stack - 0x1d8
  let mut v37: [u8; 16]; // q0 | ram 0x10956fca0 | stack - 0x1c8
  let mut v38: i64; // stack - 0x1b8 | x0
  let mut v39: i64; // stack - 0x158 | stack - 0x1b0 | x1
  let mut v40: [u8; 16]; // q3 | stack - 0x1a8
  let mut v41: [u8; 16]; // q2 | stack - 0x198
  let mut v42: u64; // stack - 0x188 | x21 | x3
  let mut v43: [u8; 16]; // q1 | ram 0x10956fc90 | stack - 0x180
  let mut v44: [u8; 16]; // q0 | ram 0x10956fca0 | stack - 0x170
  let mut v45: i64; // stack - 0x160 | x8
  let mut v46: i64; // stack - 0x158 | stack - 0x1b0 | x1
  let mut v47: u32; // stack - 0x150
  let mut v48: u32; // stack - 0x110
  let mut v49: u8; // stack - 0xf0
  let mut v50: u16; // stack - 0xdf
  let mut v51: u64; // q0 | stack - 0xd0
  let mut v52: u64; // d1 | stack - 0xc8
  let mut v53: u64; // q1 | stack - 0xc0
  let mut v54: u64; // d0 | stack - 0xb8
  let mut v55: u64; // q0 | stack - 0xb0
  let mut v56: u64; // d1 | stack - 0xa8
  let mut v57: u64; // q1 | stack - 0xa0
  let mut v58: u64; // d0 | stack - 0x98
  let mut v59: u8; // stack - 0x90
  let mut v60: [u8; 7]; // stack - 0x8f
  let mut v61: u64; // d1 | stack - 0x88
  let mut v62: u32; // stack - 0x80
  let mut v63: u32; // stack - 0x7c
  let mut v64: u64; // d0 | stack - 0x78
  let mut v65: u64; // q0 | stack - 0x70
  let mut v66: u64; // stack - 0x68 | x9
  
  v4 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app15skills_settings18SkillsSettingsPageE25observe_window_activationNCNvMBV_BT_3new0EBX_(a6,a5);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v4,0),SUB168(v4,8));
  __RINvNtCswNYa5su7Pa_12agent_skills13global_skills21observe_global_skillsNtNtCs8hsSsqM5tuH_9delta_app15skills_settings18SkillsSettingsPageNCNvMB19_B17_3news_0EB1b_(v1,a6);
  __RNvNtCswNYa5su7Pa_12agent_skills13global_skills23global_skills_directory(&mut v2);
  v53 = 0xffffffffffffffff;
  v62 = 0;
  v59 = 0xff;
  v3 = (*dat_1099fcff8)() as *mut struct_12;
  if (*v3).field_0x10 != 0x1 { // branch-flip
    v4 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v39 = SUB168(v4,8);
    v38 = SUB168(v4,0);
    (*v3).field_0x8 = v39;
    (*v3).field_0x10 = 1;
  }
  else {
    v38 = (*v3).field_0x0;
    v39 = (*v3).field_0x8;
  }
  (*v3).field_0x0 = v38 + 2;
  v45 = v38 + 1;
  v22 = CONCAT71(v60,v59);
  v24 = CONCAT44(v63,v62);
  v21 = v58;
  v23 = v61;
  v25 = v64;
  v26 = v65;
  v27 = v66;
  v13 = v2;
  v14 = v51;
  v15 = v52;
  v16 = v53;
  v17 = v54;
  v18 = v55;
  v19 = v56;
  v20 = v57;
  v28 = 0;
  v29 = 0xffffffffffffffff;
  v30 = 0xffffffffffffffff;
  v31 = 0xff;
  v32 = 0;
  v33 = 0;
  v47 = 0;
  v7 = 0;
  v8 = 8;
  v49 = 0;
  v9 = 0;
  v10 = 0;
  v11 = 1;
  v12 = 0;
  v50 = 0;
  v36._0_16_ = dat_10956fc90;
  v37._0_16_ = dat_10956fca0;
  v48 = 0;
  v40._0_16_ = *a3;
  v41._0_16_ = a3[1];
  v43._0_16_ = dat_10956fc90;
  v44._0_16_ = dat_10956fca0;
  v5 = 0;
  v6 = 0;
  v34 = a1;
  v35 = a2;
  v42 = a4;
  v46 = v39;
  __RNvMNtCs8hsSsqM5tuH_9delta_app15skills_settingsNtB2_18SkillsSettingsPage13reload_global(v1,a6);
  memcpy(a0,v1,0x288);
  return;
}
