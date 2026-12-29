// Requested: 141616bd0
// Entry: 141616bd0
// End: 141616d34
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

longlong *
FUN_141616bd0(longlong param_1,longlong param_2,longlong *param_3,undefined8 param_4,
             undefined4 *param_5,undefined8 param_6,undefined8 param_7,undefined8 param_8)

{
  int iVar1;
  uint uVar2;
  longlong lVar3;
  longlong lVar4;
  longlong *plVar5;
  uint uVar6;
  undefined4 uStack_58;
  undefined4 uStack_54;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  undefined4 uStack_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  undefined1 auStack_38 [16];
  longlong *plStack_28;
  undefined1 uStack_10;
  
  if (param_3 == (longlong *)0x0) {
    return (longlong *)0x0;
  }
  lVar3 = (**(code **)(*param_3 + 0x160))(param_3);
  if (lVar3 == 0) {
    return (longlong *)0x0;
  }
  if (param_2 == 0) {
    return (longlong *)0x0;
  }
  iVar1 = *(int *)(param_2 + 0xc);
  if (iVar1 < _DAT_1461958d4) {
    uVar6 = iVar1 >> 0x1f & 0xffff;
    uVar2 = iVar1 + uVar6;
    lVar4 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
            (longlong)(int)((uVar2 & 0xffff) - uVar6) * 0x18;
  }
  else {
    lVar4 = 0;
  }
  if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) != 0) {
    return (longlong *)0x0;
  }
  func_0x000143a54c00(auStack_38);
  uStack_10 = 1;
  plStack_28 = param_3;
  if ((param_1 != 0) && (lVar4 = FUN_141c24a90(), lVar4 != 0)) {
    if ((*(int *)(lVar4 + 0x38) <= *(int *)(param_1 + 0x38)) &&
       (*(longlong *)(*(longlong *)(param_1 + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) ==
        lVar4 + 0x30)) goto LAB_141616c9e;
  }
  param_1 = 0;
LAB_141616c9e:
  plVar5 = (longlong *)FUN_1436ebcb0(lVar3,param_1,0,0,auStack_38);
  if (plVar5 == (longlong *)0x0) {
    return (longlong *)0x0;
  }
  func_0x00014338be00(plVar5,param_3[0x50],0x145e417dc,param_8);
  uStack_58 = *param_5;
  uStack_54 = param_5[1];
  uStack_50 = param_5[2];
  uStack_4c = param_5[3];
  uStack_48 = param_5[4];
  uStack_44 = param_5[5];
  uStack_40 = param_5[6];
  uStack_3c = param_5[7];
  (**(code **)(*plVar5 + 0x668))(plVar5,param_3,param_6,&uStack_58);
  return plVar5;
}

