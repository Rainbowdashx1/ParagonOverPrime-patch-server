// Entry: 14160bc90
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14160bc90(longlong *param_1)

{
  uint *puVar1;
  char cVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  longlong lVar8;
  longlong *plVar9;
  undefined4 *puVar10;
  undefined8 uVar11;
  int iVar12;
  uint uVar13;
  int iVar14;
  longlong *plVar15;
  int iVar16;
  longlong *plStackX_18;
  longlong lStackX_20;
  undefined8 uStack_108;
  undefined8 uStack_100;
  longlong lStack_f8;
  float fStack_f0;
  undefined8 uStack_e8;
  float fStack_e0;
  float fStack_d8;
  float fStack_d4;
  float fStack_d0;
  undefined8 uStack_c8;
  undefined8 uStack_c0;
  undefined8 uStack_b8;
  undefined8 uStack_b0;
  undefined8 uStack_a8;
  undefined8 uStack_a0;
  undefined8 uStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  undefined8 uStack_80;
  undefined8 uStack_78;
  undefined8 uStack_70;
  undefined8 uStack_68;
  undefined8 uStack_60;
  undefined8 uStack_58;
  undefined8 uStack_50;
  undefined8 uStack_48;
  
  FUN_143d8fac0();
  lVar4 = FUN_141603c00(param_1);
  if (lVar4 != 0) {
    *(undefined1 *)(lVar4 + 0xb21) = 1;
    uStack_108 = &UNK_1415f1720;
    uStack_100 = (longlong *)((ulonglong)uStack_100 & 0xffffffff00000000);
    FUN_1415bb070(*(longlong *)(lVar4 + 0x788) + 0x180,&plStackX_18,param_1,&uStack_108);
  }
  lVar4 = FUN_141603c00(param_1);
  if (lVar4 == 0) {
    return;
  }
  lVar6 = *(longlong *)(lVar4 + 0x288);
  if (lVar6 != 0) {
    lVar5 = FUN_141ad14e0();
    iVar3 = *(int *)(lVar5 + 0x38);
    if ((iVar3 <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
       (*(longlong *)(*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) + (longlong)iVar3 * 8) ==
        lVar5 + 0x30)) {
      func_0x000141655320(lVar6,CONCAT71((int7)(int3)((uint)iVar3 >> 8),1));
    }
  }
  *(undefined4 *)(*(longlong *)(lVar4 + 0x288) + 0x39c) = 0x43960000;
  *(undefined4 *)(*(longlong *)(lVar4 + 0x288) + 0x3bc) = 0;
  *(undefined1 *)(*(longlong *)(lVar4 + 0x798) + 0xd1) = 1;
  *(undefined1 *)(*(longlong *)(lVar4 + 0x798) + 0xd2) = 1;
  cVar2 = *(char *)(*(longlong *)(lVar4 + 0x788) + 0x460);
  if (cVar2 == '\x01') {
    puVar1 = (uint *)(*(longlong *)(lVar4 + 0x288) + 0x3b0);
    *puVar1 = *puVar1 & 0xfffffffe;
    puVar1 = (uint *)(*(longlong *)(lVar4 + 0x288) + 0x3b0);
    *puVar1 = *puVar1 | 2;
    puVar1 = (uint *)(*(longlong *)(lVar4 + 0x288) + 0x3b8);
    *puVar1 = *puVar1 | 2;
  }
  else if (cVar2 == '\x02') {
    puVar1 = (uint *)(*(longlong *)(lVar4 + 0x288) + 0x3b0);
    *puVar1 = *puVar1 & 0xfffffffe;
    puVar1 = (uint *)(*(longlong *)(lVar4 + 0x288) + 0x3b0);
    *puVar1 = *puVar1 | 4;
    puVar1 = (uint *)(*(longlong *)(lVar4 + 0x288) + 0x3b8);
    *puVar1 = *puVar1 | 4;
  }
  lVar6 = FUN_141603d60(param_1);
  if (lVar6 == 0) goto LAB_14160c211;
  iVar3 = func_0x0001417ac4e0(lVar6);
  lVar7 = func_0x0001443f746c(&UNK_144ba66a0,&UNK_14457b294);
  lVar5 = 0;
  while (lVar7 != 0) {
    lVar8 = func_0x0001443f746c(lVar7 + 2,&UNK_14457b294);
    lVar5 = lVar7;
    lVar7 = lVar8;
  }
  FUN_141d7e0a0(&lStackX_20,lVar5 + 4,1);
  lVar7 = lStackX_20;
  plVar15 = (longlong *)(*(longlong *)(lVar4 + 0x788) + 0x110);
  lVar5 = *plVar15;
  lVar8 = (longlong)*(int *)(*(longlong *)(lVar4 + 0x788) + 0x118) * 0x10 + lVar5;
  lStack_f8 = lVar5;
  for (; plStackX_18 = plVar15, lVar5 != lVar8; lVar5 = lVar5 + 0x10) {
    if ((*(longlong *)(lVar5 + 8) == lVar7) && (param_1 != (longlong *)0x0)) {
      plVar9 = (longlong *)FUN_141f8b650(lVar5);
      plVar15 = plStackX_18;
      if (param_1 == plVar9) {
        iVar16 = (int)(lVar5 - lStack_f8 >> 4);
        if (iVar16 != -1) {
          iVar12 = (int)plStackX_18[1];
          iVar14 = (iVar12 - iVar16) + -1;
          if (0 < iVar14) {
            iVar14 = 1;
          }
          if (iVar14 != 0) {
            func_0x0001443f7454((longlong)iVar16 * 0x10 + *plStackX_18,
                                (longlong)(iVar12 - iVar14) * 0x10 + *plStackX_18,
                                (longlong)iVar14 << 4);
            iVar12 = (int)plVar15[1];
          }
          *(int *)(plVar15 + 1) = iVar12 + -1;
        }
        break;
      }
    }
    plVar15 = plStackX_18;
  }
  FUN_1415283a0(plVar15);
  lVar7 = func_0x0001443f746c(&UNK_144ba66a0,&UNK_14457b294);
  lVar5 = 0;
  while (lVar8 = lVar7, lVar8 != 0) {
    lVar7 = func_0x0001443f746c(lVar8 + 2,&UNK_14457b294);
    lVar5 = lVar8;
  }
  FUN_141d7e0a0(&plStackX_18,lVar5 + 4,1);
  plVar15 = plStackX_18;
  lVar5 = *(longlong *)(lVar4 + 0x788);
  plVar9 = (longlong *)(lVar5 + 0x110);
  FUN_141f88ac0(&uStack_108,0);
  uStack_100 = (longlong *)0x0;
  FUN_141f88ac0(&uStack_108,param_1);
  uStack_100 = plVar15;
  cVar2 = func_0x000141d81700((ulonglong)plVar15 & 0xffffffff,0);
  if ((uStack_100._4_4_ != 0 || cVar2 == '\0') &&
     (lVar7 = func_0x000141f8b2c0(&uStack_108), lVar7 != 0)) {
    func_0x000141f6db10(lVar7,uStack_100);
  }
  FUN_1415283a0(plVar9);
  iVar16 = *(int *)(lVar5 + 0x118);
  *(int *)(lVar5 + 0x118) = iVar16 + 1;
  if (*(int *)(lVar5 + 0x11c) < iVar16 + 1) {
    FUN_140813630(plVar9,iVar16);
  }
  puVar10 = (undefined4 *)((longlong)iVar16 * 0x10 + *plVar9);
  *puVar10 = (undefined4)uStack_108;
  puVar10[1] = uStack_108._4_4_;
  puVar10[2] = (undefined4)uStack_100;
  puVar10[3] = uStack_100._4_4_;
  lVar7 = func_0x0001443f746c(&UNK_144ba66f0,&UNK_14457b294);
  lVar5 = 0;
  while (lVar7 != 0) {
    lVar8 = func_0x0001443f746c(lVar7 + 2,&UNK_14457b294);
    lVar5 = lVar7;
    lVar7 = lVar8;
  }
  FUN_141d7e0a0(&plStackX_18,lVar5 + 4,1);
  plVar9 = plStackX_18;
  plVar15 = (longlong *)(lVar6 + 0x658);
  FUN_141f88ac0(&uStack_108,0);
  uStack_100 = (longlong *)0x0;
  FUN_141f88ac0(&uStack_108,param_1);
  uStack_100 = plVar9;
  cVar2 = func_0x000141d81700((ulonglong)plVar9 & 0xffffffff,0);
  if ((uStack_100._4_4_ != 0 || cVar2 == '\0') &&
     (lVar5 = func_0x000141f8b2c0(&uStack_108), lVar5 != 0)) {
    func_0x000141f6db10(lVar5,uStack_100);
  }
  FUN_1415283a0(plVar15);
  iVar16 = *(int *)(lVar6 + 0x660);
  *(int *)(lVar6 + 0x660) = iVar16 + 1;
  if (*(int *)(lVar6 + 0x664) < iVar16 + 1) {
    FUN_140813630(plVar15,iVar16);
  }
  puVar10 = (undefined4 *)((longlong)iVar16 * 0x10 + *plVar15);
  *puVar10 = (undefined4)uStack_108;
  puVar10[1] = uStack_108._4_4_;
  puVar10[2] = (undefined4)uStack_100;
  puVar10[3] = uStack_100._4_4_;
  if (*(char *)(lVar6 + 0x5dc) == '\0') {
    func_0x0001415c90b0(lVar4,&plStackX_18);
    FUN_1417aa070(lVar6,plStackX_18,1,0);
  }
  else {
    func_0x00014178f2a0(lVar6);
    FUN_14178f2c0(lVar6,&lStackX_20);
    FUN_1417aa070(lVar6,plStackX_18,1,0);
    func_0x0001417aa2b0(lVar6,lStackX_20);
  }
  *(longlong *)(lVar6 + 0x450) = lVar4;
  if (*(char *)(lVar6 + 0x42a) == '\0') {
    *(undefined1 *)(lVar6 + 0x42a) = *(undefined1 *)(*(longlong *)(lVar4 + 0x788) + 0x460);
  }
  FUN_141712080(*(undefined8 *)(lVar4 + 0x788));
  *(undefined1 *)(lVar4 + 0x570) = *(undefined1 *)(lVar6 + 0x42a);
  if ((*(char *)(lVar6 + 0x5ed) == '\x05') && (iVar3 == 1)) {
    if (*(longlong *)(lVar4 + 0x7e0) != 0) {
      *(undefined1 *)(*(longlong *)(lVar4 + 0x7e0) + 0x1d0) = 1;
      plStackX_18 = (longlong *)CONCAT71(plStackX_18._1_7_,3);
      goto LAB_14160c1ed;
    }
  }
  else {
    uVar11 = (**(code **)(*param_1 + 0x160))(param_1);
    lVar5 = func_0x00014183ec60(uVar11);
    if ((lVar5 == 0) || (cVar2 = func_0x000141843d70(lVar5), cVar2 == '\0')) {
      if (*(longlong *)(lVar4 + 0x7e0) != 0) {
        *(char *)(*(longlong *)(lVar4 + 0x7e0) + 0x1d0) = (char)iVar3;
        uVar13 = 1;
        if (0 < iVar3) {
          do {
            FUN_14160d480(param_1,uVar13 & 0xff);
            uVar13 = uVar13 + 1;
          } while ((int)uVar13 <= iVar3);
        }
      }
    }
    else {
      plStackX_18._0_1_ = 3;
      *(undefined1 *)(*(longlong *)(lVar4 + 0x7e0) + 0x1d0) = 3;
      FUN_141615b30(param_1,&plStackX_18);
      plStackX_18._0_1_ = 5;
      FUN_141615b30(param_1,&plStackX_18);
      plStackX_18 = (longlong *)CONCAT71(plStackX_18._1_7_,4);
LAB_14160c1ed:
      FUN_141615b30(param_1,&plStackX_18);
    }
  }
  FUN_141613440(param_1,0);
LAB_14160c211:
  FUN_1416a4220(*(undefined8 *)(lVar4 + 0x7c0));
  FUN_141711f40(*(undefined8 *)(lVar4 + 0x7e0),0);
  func_0x0001415c4a90(lVar4,0);
  lVar5 = func_0x00014352f8b0(*(undefined8 *)(lVar4 + 0x280));
  if (lVar5 != 0) {
    lVar7 = FUN_141a8c890();
    if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar5 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8)
        == lVar7 + 0x30)) {
      *(undefined1 *)(lVar5 + 0x3a4) = 1;
    }
  }
  if ((param_1[0x5c] != 0) && (lVar6 != 0)) {
    iVar3 = func_0x0001417ac4e0(lVar6);
    if (iVar3 == 1) {
      FUN_141d7df70(&lStackX_20,&UNK_144ba6738,1);
      FUN_143d970d0(*(undefined8 *)(param_1[0x5c] + 0xb8),&lStackX_20,1);
      lVar4 = *(longlong *)(lVar4 + 0x130);
      if (lVar4 == 0) {
        lStack_f8 = _DAT_146106cf0;
        fStack_f0 = _DAT_146106cf8;
      }
      else {
        lStack_f8 = *(undefined8 *)(lVar4 + 0x1d0);
        fStack_f0 = *(float *)(lVar4 + 0x1d8);
      }
      fStack_e0 = fStack_f0;
      uStack_108 = (undefined *)lStack_f8;
      uStack_e8 = lStack_f8;
      uStack_100 = (longlong *)CONCAT44(uStack_100._4_4_,fStack_f0);
      fStack_d8 = (float)lStack_f8 * _DAT_145ded558 * -1000.0;
      uStack_48 = 0;
      fStack_d0 = fStack_f0 * _DAT_145ded560 * -1000.0;
      plStackX_18 = (longlong *)CONCAT35(plStackX_18._5_3_,1);
      fStack_d4 = (float)((ulonglong)lStack_f8 >> 0x20) * _DAT_145ded55c * -1000.0;
      uStack_c0 = 0;
      uStack_b8 = 0;
      uStack_b0 = 0;
      uStack_a8 = 0;
      uStack_a0 = 0;
      uStack_98 = 0;
      uStack_90 = 0;
      uStack_88 = 0;
      uStack_80 = 0;
      uStack_78 = 0;
      uStack_70 = 0;
      uStack_68 = 0;
      uStack_60 = 0;
      uStack_58 = 0;
      uStack_50 = 0;
      uStack_c8 = 0x3f80000000000000;
      uVar11 = (**(code **)(*param_1 + 0x160))(param_1);
      cVar2 = FUN_1434d3640(uVar11,&uStack_c8,&uStack_108,&fStack_d8,&plStackX_18,0x1462a81a0);
      if (cVar2 != '\0') {
        FUN_141d7df70(&lStackX_20,&UNK_144ba6748,1);
        uStack_e8 = uStack_b0;
        fStack_e0 = (float)(undefined4)uStack_a8;
        FUN_143d97520(*(undefined8 *)(param_1[0x5c] + 0xb8),&lStackX_20,&uStack_e8);
      }
    }
    else {
      FUN_141d7df70(&plStackX_18,&UNK_144ba6738,1);
      FUN_143d970d0(*(undefined8 *)(param_1[0x5c] + 0xb8),&plStackX_18,2);
    }
  }
  return;
}


