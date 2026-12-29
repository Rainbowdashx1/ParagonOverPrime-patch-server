// Requested: 141617fc0
// Entry: 141617fc0
// End: 141618247
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

longlong FUN_141617fc0(longlong param_1,longlong param_2,longlong *param_3,undefined8 param_4,
                      undefined4 param_5,longlong param_6,undefined8 param_7)

{
  int iVar1;
  longlong lVar2;
  char cVar3;
  byte bVar4;
  uint uVar5;
  longlong lVar6;
  longlong lVar7;
  longlong lVar8;
  uint uVar9;
  longlong unaff_GS_OFFSET;
  ulonglong auStackX_18 [2];
  undefined4 uStack_68;
  undefined4 uStack_64;
  undefined8 uStack_60;
  undefined4 uStack_58;
  undefined4 uStack_54;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  undefined1 auStack_48 [16];
  longlong *plStack_38;
  undefined1 uStack_20;
  
  if (param_3 == (longlong *)0x0) {
    return 0;
  }
  lVar6 = (**(code **)(*param_3 + 0x160))(param_3);
  if (lVar6 == 0) {
    return 0;
  }
  if (param_2 == 0) {
    return 0;
  }
  iVar1 = *(int *)(param_2 + 0xc);
  if (iVar1 < _DAT_1461958d4) {
    uVar9 = iVar1 >> 0x1f & 0xffff;
    uVar5 = iVar1 + uVar9;
    lVar7 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
            (longlong)(int)((uVar5 & 0xffff) - uVar9) * 0x18;
  }
  else {
    lVar7 = 0;
  }
  if ((*(uint *)(lVar7 + 8) >> 0x1d & 1) != 0) {
    return 0;
  }
  func_0x000143a54c00(auStack_48);
  uStack_20 = 1;
  plStack_38 = param_3;
  if ((param_1 != 0) && (lVar7 = FUN_141c24790(), lVar7 != 0)) {
    if ((*(int *)(lVar7 + 0x38) <= *(int *)(param_1 + 0x38)) &&
       (*(longlong *)(*(longlong *)(param_1 + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8) ==
        lVar7 + 0x30)) goto LAB_14161808f;
  }
  param_1 = 0;
LAB_14161808f:
  lVar6 = FUN_1436ebcb0(lVar6,param_1,0,0,auStack_48);
  if (lVar6 == 0) {
    return 0;
  }
  *(undefined8 *)(lVar6 + 0x270) = param_4;
  *(undefined4 *)(lVar6 + 0x278) = param_5;
  if (param_6 != 0) {
    func_0x00014338be00(lVar6,param_6,0x145e417dc,param_7);
  }
  lVar8 = func_0x0001443f746c(&UNK_144b9fad0,&UNK_14457b294);
  lVar7 = 0;
  while (lVar2 = lVar8, lVar2 != 0) {
    lVar8 = func_0x0001443f746c(lVar2 + 2,&UNK_14457b294);
    lVar7 = lVar2;
  }
  FUN_141d7e0a0(auStackX_18,lVar7 + 4,1);
  FUN_141f88ac0(&uStack_68,0);
  uStack_60 = 0;
  FUN_141f88ac0(&uStack_68,lVar6);
  uStack_60 = auStackX_18[0];
  cVar3 = func_0x000141d81700(auStackX_18[0] & 0xffffffff,0);
  if ((uStack_60._4_4_ != 0 || cVar3 == '\0') &&
     (lVar7 = func_0x000141f8b2c0(&uStack_68), lVar7 != 0)) {
    func_0x000141f6db10(lVar7,uStack_60);
  }
  uStack_58 = uStack_68;
  uStack_54 = uStack_64;
  uStack_50 = (undefined4)uStack_60;
  uStack_4c = uStack_60._4_4_;
  if ((*(int *)(*(longlong *)(*(longlong *)(unaff_GS_OFFSET + 0x58) + (ulonglong)__tls_index * 8) +
               0xf8) < _DAT_1460a0328) && (FUN_1443f18d4(&DAT_1460a0328), _DAT_1460a0328 == -1)) {
    FUN_141d7df70(&DAT_1460a0320,&UNK_144b84078,1);
    FUN_1443f1874(&DAT_1460a0328);
  }
  bVar4 = FUN_141f65310(param_2,_DAT_1460a0320,&uStack_58);
  *(byte *)(param_2 + 0x18e) = *(byte *)(param_2 + 0x18e) | bVar4;
  return lVar6;
}

