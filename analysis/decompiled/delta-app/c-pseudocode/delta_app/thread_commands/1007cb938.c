// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::thread_commands::validate_show_message_range
// Address: 0x1007cb938; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands27validate_show_message_range(unsigned long *a0,char a1,long a2,unsigned long a3)
{
  unsigned int v1 [2]; // stack - 0x38 | w8
  char *v2; // x0
  unsigned long v3; // x0 | x1
  unsigned long v4; // stack - 0x30 | x8
  unsigned long v5; // stack - 0x28 | x9
  
  if (a1 != '\x02') { // branch-flip
    if (!a2) {
      *a0 = 0;
      return;
    }
    v2 = "--messages requires --format messagesdeltaprovide at least one --thread, --keyword, or --edited-pathno cloud credentials; sign in from the app, or set DELTA_IMPERSONATE and CLOUD_INTERNAL_API_KEYthread_mount_owners_schema_versionCREATE TABLE IF NOT EXISTS app_thread_mount_owners (\n            thread_id TEXT NOT NULL,\n            owner TEXT NOT NULL,\n            state_json TEXT NOT NULL,\n            history_id BLOB NOT NULL,\n            thread_stub BLOB,\n            PRIMARY KEY (thread_id, owner)\n        )";
    v3 = 0x25;
  }
  else {
    if (a2) {
      __RNvNtCsd3o7nXBhynO_6thread10transcript19parse_message_range(v1,a2,a3);
      if (v1[0] & 1) {
        *a0 = 2;
        a0[1] = v4;
        return;
      }
      a0[2] = v5;
      *a0 = 1;
      a0[1] = v4;
      return;
    }
    v2 = "--format messages requires --messages FIRST-LAST--messages requires --format messagesdeltaprovide at least one --thread, --keyword, or --edited-pathno cloud credentials; sign in from the app, or set DELTA_IMPERSONATE and CLOUD_INTERNAL_API_KEYthread_mount_owners_schema_versionCREATE TABLE IF NOT EXISTS app_thread_mount_owners (\n            thread_id TEXT NOT NULL,\n            owner TEXT NOT NULL,\n            state_json TEXT NOT NULL,\n            history_id BLOB NOT NULL,\n            thread_stub BLOB,\n            PRIMARY KEY (thread_id, owner)\n        )";
    v3 = 0x30;
  }
  v3 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(v2,v3);
  *a0 = 2;
  a0[1] = v3;
  return;
}
