// Entry: 141e12d60
// Requested addresses: 141e12d60
// Status: ok

void FUN_141e12d60(longlong param_1,undefined8 param_2,longlong param_3,undefined8 param_4)

{
  longlong lVar1;
  undefined8 uVar2;
  longlong lVar3;
  
  lVar1 = *(longlong *)(param_1 + 0x20);
  lVar3 = FUN_141e34090();
  if (lVar3 != 0) {
    if ((*(int *)(lVar3 + 0x38) <= *(int *)(lVar1 + 0x38)) &&
       (*(longlong *)(*(longlong *)(lVar1 + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8) ==
        lVar3 + 0x30)) {
      param_2 = FUN_141f6f930(param_2,lVar1);
    }
  }
  uVar2 = *(undefined8 *)(param_3 + 0x88);
  *(longlong *)(param_3 + 0x88) = param_1;
  (**(code **)(param_1 + 0xd8))(param_2,param_3,param_4);
  *(undefined8 *)(param_3 + 0x88) = uVar2;
  return;
}


