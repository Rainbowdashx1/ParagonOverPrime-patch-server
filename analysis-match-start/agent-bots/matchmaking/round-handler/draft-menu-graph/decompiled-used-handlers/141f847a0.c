// Entry: 141f847a0
// Requested addresses: 141f847a0
// Status: ok

void FUN_141f847a0(undefined8 param_1,longlong param_2,undefined8 param_3)

{
  longlong lVar1;
  undefined8 uVar2;
  longlong lVar3;
  longlong lVar4;
  
  lVar3 = **(longlong **)(param_2 + 0x20);
  *(longlong **)(param_2 + 0x20) = *(longlong **)(param_2 + 0x20) + 1;
  if ((*(uint *)(lVar3 + 0xb0) & 0x400) == 0) {
    FUN_141f63340(param_1,lVar3,param_2,param_3,FUN_141f75990);
    return;
  }
  lVar1 = *(longlong *)(lVar3 + 0x20);
  lVar4 = FUN_141e34090();
  if (lVar4 != 0) {
    if ((*(int *)(lVar4 + 0x38) <= *(int *)(lVar1 + 0x38)) &&
       (*(longlong *)(*(longlong *)(lVar1 + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) ==
        lVar4 + 0x30)) {
      param_1 = FUN_141f6f930(param_1,lVar1);
    }
  }
  uVar2 = *(undefined8 *)(param_2 + 0x88);
  *(longlong *)(param_2 + 0x88) = lVar3;
  (**(code **)(lVar3 + 0xd8))(param_1,param_2,param_3);
  *(undefined8 *)(param_2 + 0x88) = uVar2;
  return;
}


