// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::zed_subscription::zed_subscription_configuration
// Address: 0x1038c7798; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common16zed_subscription30zed_subscription_configuration(struct_58 *a0,unsigned long a1,char a2,unsigned int a3,unsigned char a4,int a5,unsigned int a6,unsigned char a7)
{
  unsigned int v1; // w2 | w24 | w8
  long v2; // x1
  char v3 [16]; // d0 | q0 | stack - 0x90 | stack - 0xc7 | stack - 0xc8 | w8
  char v4; // stack - 0xc8 | w8
  char v5; // stack - 0x78 | stack - 0xe1 | stack - 0xe2 | w11
  undefined6 v6; // stack - 0xe8
  bool v7; // tmpzr | zr
  char *v8; // x0 | x10 | x11 | x13 | x8
  unsigned long v9; // x1 | x12 | x25
  char v10; // stack - 0x78 | w11 | w22
  unsigned char v11; // w20
  char *v12; // x10 | x11 | x24
  char *v13; // x0 | x11 | x13 | x25 | x8 | x9
  unsigned long v14; // x26
  unsigned long v15; // x1 | x12 | x27
  unsigned char v16; // w28
  unsigned char v17; // w20 | w28 | w3 | w8
  char v18; // stack - 0xe2
  char v19; // stack - 0xe1
  undefined6 v20; // stack - 0xe0
  char v21; // stack - 0xda
  char v22; // stack - 0xd9
  undefined6 v23; // stack - 0xd8
  char v24; // stack - 0xd2
  char v25; // stack - 0xd1
  undefined6 v26; // stack - 0xd0
  char v27; // stack - 0xca
  char v28 [15]; // stack - 0xc7
  unsigned long v29; // stack - 0xb8 | x8
  unsigned long v30; // d0 | stack - 0xb0
  undefined7 v31; // stack - 0x6f | stack - 0xa8
  char v32; // stack - 0x68 | stack - 0xa1
  undefined7 v33; // stack - 0x67 | stack - 0xa0
  unsigned long v34; // stack - 0x80 | stack - 0xb8 | x8
  undefined7 v35; // stack - 0x77
  char v36; // stack - 0x70 | stack - 0xd9 | stack - 0xda
  undefined7 v37; // stack - 0x6f | stack - 0xa8
  char v38; // stack - 0x68 | stack - 0xa1 | stack - 0xd1 | stack - 0xd2
  undefined7 v39; // stack - 0x67 | stack - 0xa0
  
  if (!(a1 & 1)) {
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&a0->field_0x20[0x18],"Sign in to have access to Zed\'s complete agentic experience with hosted models.Sign In to Use Zed AIProPro TrialVIPStudentThis organization doesn\'t have access to hosted models.Your role in this organization doesn\'t include hosted model access.Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account",0x4f);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v5,"Sign In to Use Zed AIProPro TrialVIPStudentThis organization doesn\'t have access to hosted models.Your role in this organization doesn\'t include hosted model access.Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account",0x15);
    v27 = (char)((undefined7)v39 >> 0x30);
    v26 = (undefined6)v39;
    v24 = (char)((undefined7)v37 >> 0x30);
    v23 = (undefined6)v37;
    a0->field_0x50 = 0xff;
    *(char *)&a0->field_0x68 = 0xff;
    a0->field_0x98 = 0xfe;
    a0->field_0xe0 = 0;
    a0->field_0x0 = 0;
    *(unsigned long *)a0->field_0x1 = CONCAT17(v5,CONCAT16(v18,v6));
    *(unsigned long *)&a0->field_0x1[8] = CONCAT17(v36,v35);
    a0->field_0x10 = CONCAT17(v24,CONCAT61(v23,v36));
    a0->field_0x18 = CONCAT17(v27,CONCAT61(v26,v38));
    a0->field_0xe1 = a2;
    goto label_1038c7ce0;
  }
  v1 = a3;
  if (!(a3 & 0xff))
    v1 = 0xffffffff;
  v1 &= 0xff;
  if (3 <= v1) {
    if (v1 <= 4) {
      v8 = &dat_108266128;
      if (v1 != 3)
        v8 = "VIPStudentThis organization doesn\'t have access to hosted models.Your role in this organization doesn\'t include hosted model access.Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
      v9 = 8;
      if (v1 != 3)
        v9 = 3;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v4,v8,v9);
label_1038c7a68:
      if (v4 == '\xff') goto label_1038c782c;
      goto label_1038c796c;
    }
    if (v1 == 5) {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v4,"StudentThis organization doesn\'t have access to hosted models.Your role in this organization doesn\'t include hosted model access.Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account",7);
      goto label_1038c7a68;
    }
    v4 = '\xff';
    v10 = 0xff;
label_1038c7a84:
    if (a7 == 2) goto label_1038c79d8;
label_1038c783c:
    v7 = (a7 & 1) == 0;
    v9 = 0x43;
    if (v7)
      v9 = 0x37;
    v8 = "Your role in this organization doesn\'t include hosted model access.Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
    if (v7)
      v8 = "This organization doesn\'t have access to hosted models.Your role in this organization doesn\'t include hosted model access.Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
    v17 = 0;
    if ((5 < (a3 & 0xff)) || (!(1 << (unsigned long)(a3 & 0x1f) & 0x3aU))) goto label_1038c7b7c;
    v11 = 2;
    v14 = 0x17;
    v15 = 0x13;
    v12 = "https://zed.dev/account";
    v13 = "Manage Subscriptionhttps://zed.dev/account";
    v17 = 0;
    goto label_1038c7c40;
  }
  v8 = "ProPro TrialVIPStudentThis organization doesn\'t have access to hosted models.Your role in this organization doesn\'t include hosted model access.Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
  if (v1 != 1)
    v8 = "Pro TrialVIPStudentThis organization doesn\'t have access to hosted models.Your role in this organization doesn\'t include hosted model access.Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
  v9 = 3;
  if (v1 != 1)
    v9 = 9;
  v13 = &dat_10828e880;
  if (v1)
    v13 = v8;
  v15 = 4;
  if (v1)
    v15 = v9;
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v4,v13,v15);
  if (v4 != '\xff') {
label_1038c796c:
    *(unsigned long *)v3 = (unsigned long)&v4;
    v35 = (undefined7)((unsigned long)v3 >> 8);
    v5 = SUB81(v3,0);
    v37 = 0x103b200;
    v36 = 0x78;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x1093b7051,&v5);
    v9 = CONCAT17(v22,CONCAT16(v21,v20));
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v5,v9,CONCAT17(v25,CONCAT16(v24,v23)));
    v2 = CONCAT17(v19,CONCAT16(v18,v6));
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v2,1);
    v30 = CONCAT17(v36,v35);
    v10 = v5;
    v31 = v37;
    v32 = v38;
    v33 = v39;
    goto label_1038c7a84;
  }
label_1038c782c:
  v10 = 0xff;
  if (a7 != 2) goto label_1038c783c;
label_1038c79d8:
  v1 = a3 & 0xff;
  if (6 <= v1) { // branch-flip
label_1038c7a9c:
    if (v1 != 0xff) { // branch-flip
      v17 = 0;
      v16 = 0;
label_1038c7ac8:
      if ((a3 & 0xff) <= 2) {
        v17 = v16; // branch-flip
        if (a3 & 0xff) {
          if ((a3 & 0xff) == 1) {
            v12 = "https://zed.dev/account";
            v13 = "Manage Subscriptionhttps://zed.dev/account";
            v11 = 2;
            v14 = 0x17;
            v15 = 0x13;
            v9 = 0x45;
            v8 = "You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
            goto label_1038c7c40;
          }
          v8 = "You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
          v9 = 0x3e;
        }
        else {
          v8 = "Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
          v9 = 0x2c;
          if (a5) goto label_1038c7b58;
        }
        goto label_1038c7b7c;
      }
      if ((a3 & 0xff) == 3) goto label_1038c7b0c;
      v12 = "https://zed.dev/account";
      v13 = "Manage Subscriptionhttps://zed.dev/account";
      v11 = 2;
      v14 = 0x17;
      v15 = 0x13;
      if ((a3 & 0xff) != 4) { // branch-flip
        v9 = 0x49;
        v8 = "You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
      }
      else {
        v9 = 0x45;
        v8 = "You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
      }
    }
    else {
      v16 = 0;
      v17 = 0;
      v8 = "Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
      v9 = 0x2c;
      if (!a5) goto label_1038c7b7c;
label_1038c7b58:
      v8 = "Subscribe for access to Zed\'s hosted models.Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
      v9 = 0x2c;
      v17 = v16; // branch-flip
      if (a6 & 1) {
        v8 = "Subscribe for access to Zed\'s hosted models. Start with a 14 day free trial.You have access to Zed\'s hosted models through your Pro subscription.You have access to Zed\'s hosted models through your Pro trial.Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
        v9 = 0x4c;
label_1038c7ba8:
        v7 = a5 == 0;
        v13 = "Start 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
        if (v7)
          v13 = "Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
        v15 = 0x1b;
        v12 = "https://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
        if (v7) {
          v15 = 0xe;
          v12 = "https://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
        }
        v14 = 0x23;
        if (v7)
          v14 = 0x1f;
        v11 = (unsigned char)a5 ^ 1;
        v17 = v16;
      }
      else {
label_1038c7b7c:
        v11 = 2;
        v12 = "https://zed.dev/account";
        v14 = 0x17;
        v15 = 0x13;
        v13 = "Manage Subscriptionhttps://zed.dev/account";
        if (a6) { // branch-flip
          v12 = "https://zed.dev/account";
          v13 = "Manage Subscriptionhttps://zed.dev/account";
          v16 = v17;
          if (!(a7 & 1)) goto label_1038c7ba8;
        }
        else {
        }
      }
    }
  }
  else {
    v17 = 1;
    v16 = 1;
    if (1 << (unsigned long)(a3 & 0x1f) & 0x36U) goto label_1038c7ac8;
    if (v1 != 3) goto label_1038c7a9c;
    v17 = a4;
label_1038c7b0c:
    v12 = "https://zed.dev/account";
    v13 = "Manage Subscriptionhttps://zed.dev/account";
    if (a4) { // branch-flip
      if (a4 != 2) { // branch-flip
        v11 = 2;
        v14 = 0x17;
        v15 = 0x13;
        v9 = 0x41;
        v8 = "You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
      }
      else {
        v14 = 0x17;
        v15 = 0x13;
        v9 = 0x2e;
        v8 = "Your organization has a Business subscription.Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
        v11 = 2;
      }
    }
    else {
      v11 = 2;
      v14 = 0x17;
      v15 = 0x13;
      v9 = 0x46;
      v8 = "Zed\'s hosted models are disabled by your organization\'s configuration.You have access to Zed\'s hosted models through your organization.You have access to Zed\'s hosted models through your VIP subscription.You have access to Zed\'s hosted models through your Student subscription.Upgrade to Prohttps://zed.dev/account/upgradeStart 14-Day Free Pro Trialhttps://zed.dev/account/start-trialManage Subscriptionhttps://zed.dev/account";
    }
  }
label_1038c7c40:
  memcpy(&v3[1],&v28,0xf);
  v3[0] = v4;
  v34 = v29;
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&a0->field_0x20[0x18],v8,v9);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v5,v13,v15);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0->field_0x20,v12,v14);
  v26 = (undefined6)((undefined7)v39 >> 8);
  v25 = (char)v39;
  v20 = (undefined6)((undefined7)v35 >> 8);
  v19 = (char)v35;
  v23 = (undefined6)((undefined7)v37 >> 8);
  v22 = (char)v37;
  a0->field_0x50 = v10;
  *(unsigned long *)a0->field_0x51 = v30;
  *(unsigned long *)&a0->field_0x51[8] = CONCAT17(v32,v31);
  a0->field_0x60 = CONCAT71(v33,v32);
  a0->field_0x68 = *(unsigned long *)v3;
  a0->field_0x70 = *(unsigned long *)&v3[8];
  a0->field_0x78 = v34;
  a0->field_0x98 = 0xfe;
  a0->field_0xe0 = v17 & 1;
  a0->field_0x0 = 1;
  a0->field_0x1[0] = v11;
  a0->field_0x10 = CONCAT62(v23,CONCAT11(v22,v36));
  a0->field_0x18 = CONCAT62(v26,CONCAT11(v25,v38));
  *(unsigned long *)&a0->field_0x1[1] = CONCAT17(v19,CONCAT16(v5,v6));
  *(unsigned long *)&a0->field_0x1[9] = CONCAT17(v22,CONCAT16(v36,v20));
  a0->field_0xe1 = 0;
label_1038c7ce0:
  a0->field_0x80 = 0xff;
  return;
}
