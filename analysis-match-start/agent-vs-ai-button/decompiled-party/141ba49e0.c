// Entry: 141ba49e0
// Requested addresses: 141ba49e0
// Status: ok

void FUN_141ba49e0(undefined8 param_1,longlong param_2,undefined1 *param_3)

{
  undefined1 uVar1;
  
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  uVar1 = FUN_1414ee360();
  *param_3 = uVar1;
  return;
}


