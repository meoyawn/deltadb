// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::skills_settings::SkillsSettingsPage>::new
// Address: 0x1010b0d0c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app15skills_settingsNtB2_18SkillsSettingsPage3new(void *a0,unsigned long a1,unsigned long a2,char (*a3)[16],unsigned long a4,unsigned long a5,unsigned long a6)
{
  char v1 [24]; // stack - 0x360
  unsigned long v2; // d0 | stack - 0xd8
  struct_12 *v3; // x0 | x25
  unsigned __int128 v4; // x1:x0
  unsigned long v5; // stack - 0x348
  unsigned long v6; // stack - 0x330
  unsigned long v7; // stack - 0x318
  unsigned long v8; // stack - 0x310
  unsigned long v9; // stack - 0x308
  unsigned long v10; // stack - 0x300
  unsigned long v11; // stack - 0x2f8
  unsigned long v12; // stack - 0x2f0
  unsigned long v13; // d0 | stack - 0x2e8 | stack - 0xd8
  unsigned long v14; // q0 | stack - 0x2e0 | stack - 0xd0
  unsigned long v15; // d1 | stack - 0x2d8 | stack - 0xc8
  unsigned long v16; // q1 | stack - 0x2d0 | stack - 0xc0
  unsigned long v17; // d0 | stack - 0x2c8 | stack - 0xb8
  unsigned long v18; // q0 | stack - 0x2c0 | stack - 0xb0
  unsigned long v19; // d1 | stack - 0x2b8 | stack - 0xa8
  unsigned long v20; // q1 | stack - 0x2b0 | stack - 0xa0
  unsigned long v21; // d0 | stack - 0x2a8 | stack - 0x98
  unsigned long v22; // q0 | stack - 0x2a0
  unsigned long v23; // d1 | stack - 0x298 | stack - 0x88
  unsigned long v24; // q1 | stack - 0x290
  unsigned long v25; // d0 | stack - 0x288 | stack - 0x78
  unsigned long v26; // q0 | stack - 0x280 | stack - 0x70
  unsigned long v27; // stack - 0x278 | stack - 0x68 | x9
  char v28; // stack - 0x270
  unsigned long v29; // stack - 0x268
  unsigned long v30; // stack - 0x250
  char v31; // stack - 0x220
  unsigned int v32; // stack - 0x210
  char v33; // stack - 0x1f0
  unsigned long v34; // stack - 0x1e8 | x0 | x24
  unsigned long v35; // stack - 0x1e0 | x1 | x23
  char v36 [16]; // q1 | ram 0x10956fc90 | stack - 0x1d8
  char v37 [16]; // q0 | ram 0x10956fca0 | stack - 0x1c8
  long v38; // stack - 0x1b8 | x0
  long v39; // stack - 0x158 | stack - 0x1b0 | x1
  char v40 [16]; // q3 | stack - 0x1a8
  char v41 [16]; // q2 | stack - 0x198
  unsigned long v42; // stack - 0x188 | x21 | x3
  char v43 [16]; // q1 | ram 0x10956fc90 | stack - 0x180
  char v44 [16]; // q0 | ram 0x10956fca0 | stack - 0x170
  long v45; // stack - 0x160 | x8
  long v46; // stack - 0x158 | stack - 0x1b0 | x1
  unsigned int v47; // stack - 0x150
  unsigned int v48; // stack - 0x110
  char v49; // stack - 0xf0
  unsigned short v50; // stack - 0xdf
  unsigned long v51; // q0 | stack - 0xd0
  unsigned long v52; // d1 | stack - 0xc8
  unsigned long v53; // q1 | stack - 0xc0
  unsigned long v54; // d0 | stack - 0xb8
  unsigned long v55; // q0 | stack - 0xb0
  unsigned long v56; // d1 | stack - 0xa8
  unsigned long v57; // q1 | stack - 0xa0
  unsigned long v58; // d0 | stack - 0x98
  char v59; // stack - 0x90
  undefined7 v60; // stack - 0x8f
  unsigned long v61; // d1 | stack - 0x88
  unsigned int v62; // stack - 0x80
  unsigned int v63; // stack - 0x7c
  unsigned long v64; // d0 | stack - 0x78
  unsigned long v65; // q0 | stack - 0x70
  unsigned long v66; // stack - 0x68 | x9
  
  v4 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app15skills_settings18SkillsSettingsPageE25observe_window_activationNCNvMBV_BT_3new0EBX_(a6,a5);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v4,0),SUB168(v4,8));
  __RINvNtCswNYa5su7Pa_12agent_skills13global_skills21observe_global_skillsNtNtCs8hsSsqM5tuH_9delta_app15skills_settings18SkillsSettingsPageNCNvMB19_B17_3news_0EB1b_(v1,a6);
  __RNvNtCswNYa5su7Pa_12agent_skills13global_skills23global_skills_directory(&v2);
  v53 = 0xffffffffffffffff;
  v62 = 0;
  v59 = 0xff;
  v3 = (struct_12 *)(*dat_1099fcff8)();
  if (v3->field_0x10 != '\x01') { // branch-flip
    v4 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v39 = SUB168(v4,8);
    v38 = SUB168(v4,0);
    v3->field_0x8 = v39;
    v3->field_0x10 = 1;
  }
  else {
    v38 = v3->field_0x0;
    v39 = v3->field_0x8;
  }
  v3->field_0x0 = v38 + 2;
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
  memcpy(&v36,&dat_10956fc90,0x10);
  memcpy(&v37,&dat_10956fca0,0x10);
  v48 = 0;
  *(unsigned __int128 *)v40 = *a3;
  *(unsigned __int128 *)v41 = a3[1];
  memcpy(&v43,&dat_10956fc90,0x10);
  memcpy(&v44,&dat_10956fca0,0x10);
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
