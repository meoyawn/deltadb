// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::thread_commands::validate_show_message_range
// Address: 0x1007cb938; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands27validate_show_message_range(mut a0: *mut u64, mut a1: u8, mut a2: i64, mut a3: u64)
{
  let mut v1: [u32; 2]; // stack - 0x38 | w8
  let mut v2: *mut u8; // x0
  let mut v3: u64; // x0 | x1
  let mut v4: u64; // stack - 0x30 | x8
  let mut v5: u64; // stack - 0x28 | x9
  
  if a1 != 0x2 { // branch-flip
    if a2 == 0 {
      *a0 = 0;
      return;
    }
    v2 = ___messages_requires___format_messagesdeltaprovide_at_least_one___thread____keyword__or___edited_pathno_cloud_credentials__sign_in_from_the_app__or_set_DELTA_IMPERSONATE_and_CLOUD_INTERNAL_API_KEYthread_mount_owners_schema_versionCREATE_TABLE_IF_NOT_EXISTS_app_thread_mount_owners___n____________thread_id_TEXT_NOT_NULL__n____________owner_TEXT_NOT_NULL__n____________state_json_TEXT_NOT_NULL__n____________history_id_BLOB_NOT_NULL__n____________thread_stub_BLOB__n____________PRIMARY_KEY__thread_id__owner__n__________;
    v3 = 0x25;
  }
  else {
    if a2 != 0 {
      __RNvNtCsd3o7nXBhynO_6thread10transcript19parse_message_range(v1,a2,a3);
      if v1[0] & 1 != 0 {
        *a0 = 2;
        a0[1] = v4;
        return;
      }
      a0[2] = v5;
      *a0 = 1;
      a0[1] = v4;
      return;
    }
    v2 = ___format_messages_requires___messages_FIRST_LAST__messages_requires___format_messagesdeltaprovide_at_least_one___thread____keyword__or___edited_pathno_cloud_credentials__sign_in_from_the_app__or_set_DELTA_IMPERSONATE_and_CLOUD_INTERNAL_API_KEYthread_mount_owners_schema_versionCREATE_TABLE_IF_NOT_EXISTS_app_thread_mount_owners___n____________thread_id_TEXT_NOT_NULL__n____________owner_TEXT_NOT_NULL__n____________state_json_TEXT_NOT_NULL__n____________history_id_BLOB_NOT_NULL__n____________thread_stub_BLOB__n____________PRIMARY_KEY__thread_id__owner__n__________;
    v3 = 0x30;
  }
  v3 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(v2,v3);
  *a0 = 2;
  a0[1] = v3;
  return;
}
