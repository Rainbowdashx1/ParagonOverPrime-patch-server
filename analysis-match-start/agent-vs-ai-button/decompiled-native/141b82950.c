// Entry: 141b82950
// Requested addresses: 141b82950
// Status: ok

void FUN_141b82950(undefined8 param_1,longlong param_2,undefined1 *param_3)

{
  undefined1 uVar1;
  
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  uVar1 = FUN_141a06310();
  *param_3 = uVar1;
  return;
}


