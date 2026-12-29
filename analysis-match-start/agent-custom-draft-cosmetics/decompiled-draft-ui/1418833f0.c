// Function: FUN_1418833f0
// Entry: 1418833f0
// Status: ok

/* WARNING: Removing unreachable block (ram,0x000141883ddc) */
/* WARNING: Removing unreachable block (ram,0x000141883e01) */
/* WARNING: Removing unreachable block (ram,0x000141883e24) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1418833f0(longlong *param_1)

{
  longlong *plVar1;
  undefined8 uVar2;
  char cVar3;
  uint uVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  undefined4 *puVar8;
  longlong *plVar9;
  undefined8 *puVar10;
  code **ppcVar11;
  ulonglong uVar12;
  longlong *plVar13;
  undefined **ppuVar14;
  uint uVar15;
  int iVar16;
  longlong lVar17;
  undefined8 uVar18;
  longlong *plVar19;
  int iVar20;
  uint uVar21;
  undefined1 auStack_178 [32];
  undefined1 uStack_158;
  undefined4 uStack_150;
  undefined8 uStack_148;
  undefined8 uStack_140;
  undefined1 auStack_138 [8];
  longlong *plStack_130;
  uint uStack_128;
  longlong *plStack_120;
  int iStack_118;
  undefined8 uStack_108;
  undefined8 uStack_100;
  longlong *plStack_f8;
  undefined8 uStack_e8;
  undefined1 auStack_e0 [8];
  code *pcStack_d8;
  undefined8 uStack_d0;
  undefined **ppuStack_c8;
  undefined8 uStack_c0;
  undefined *puStack_b8;
  undefined8 uStack_b0;
  undefined8 uStack_a8;
  undefined8 uStack_a0;
  undefined8 *puStack_98;
  int iStack_90;
  undefined1 auStack_88 [8];
  undefined8 uStack_80;
  code *pcStack_78;
  undefined **ppuStack_68;
  undefined *puStack_58;
  longlong *plStack_50;
  undefined4 uStack_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  ulonglong uStack_30;
  
  uStack_30 = _DAT_146061e68 ^ (ulonglong)auStack_178;
  uStack_128 = 0;
  uStack_e8 = uStack_e8 & 0xffffffff00000000;
  func_0x000141596740();
  FUN_143156f60(*(undefined8 *)(param_1[0x58] + 0x260),&plStack_120);
  plVar19 = plStack_120 + iStack_118;
  for (plVar13 = plStack_120; plVar13 != plVar19; plVar13 = plVar13 + 1) {
    lVar17 = *plVar13;
    if (lVar17 != 0) {
      lVar5 = FUN_141b5cb10();
      if ((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar17 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar17 + 0x10) + 0x30) +
           (longlong)*(int *)(lVar5 + 0x38) * 8) == lVar5 + 0x30)) {
        *(longlong **)(lVar17 + 0x2c8) = param_1;
        lVar6 = func_0x0001443f746c(&UNK_144bd4190,&UNK_14457b294);
        lVar5 = 0;
        while (lVar6 != 0) {
          lVar7 = func_0x0001443f746c(lVar6 + 2,&UNK_14457b294);
          lVar5 = lVar6;
          lVar6 = lVar7;
        }
        FUN_141d7e0a0(&plStack_130,lVar5 + 4,1);
        plVar1 = plStack_130;
        plVar9 = (longlong *)(lVar17 + 0x298);
        FUN_141f88ac0(&uStack_148,0);
        uStack_140 = (longlong *)0x0;
        FUN_141f88ac0(&uStack_148,param_1);
        uStack_140 = plVar1;
        cVar3 = func_0x000141d81700((ulonglong)plVar1 & 0xffffffff,0);
        if ((uStack_140._4_4_ != 0 || cVar3 == '\0') &&
           (lVar5 = func_0x000141f8b2c0(&uStack_148), lVar5 != 0)) {
          func_0x000141f6db10(lVar5,uStack_140);
        }
        FUN_1415283a0(plVar9);
        iVar20 = *(int *)(lVar17 + 0x2a0);
        *(int *)(lVar17 + 0x2a0) = iVar20 + 1;
        if (*(int *)(lVar17 + 0x2a4) < iVar20 + 1) {
          FUN_140813630(plVar9,iVar20);
        }
        puVar8 = (undefined4 *)((longlong)iVar20 * 0x10 + *plVar9);
        *puVar8 = (undefined4)uStack_148;
        puVar8[1] = uStack_148._4_4_;
        puVar8[2] = (int)uStack_140;
        puVar8[3] = uStack_140._4_4_;
        iVar20 = (int)param_1[0x5b];
        *(int *)(param_1 + 0x5b) = iVar20 + 1;
        if (*(int *)((longlong)param_1 + 0x2dc) < iVar20 + 1) {
          FUN_1408133f0(param_1 + 0x5a,iVar20);
        }
        *(longlong *)(param_1[0x5a] + (longlong)iVar20 * 8) = lVar17;
      }
    }
  }
  if (plStack_120 != (longlong *)0x0) {
    FUN_141ca4720(plStack_120);
  }
  FUN_143156f60(*(undefined8 *)(param_1[0x59] + 0x260),&plStack_120);
  plVar19 = plStack_120 + iStack_118;
  for (plVar13 = plStack_120; plVar13 != plVar19; plVar13 = plVar13 + 1) {
    lVar17 = *plVar13;
    if (lVar17 != 0) {
      lVar5 = FUN_141b5cb10();
      if ((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar17 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar17 + 0x10) + 0x30) +
           (longlong)*(int *)(lVar5 + 0x38) * 8) == lVar5 + 0x30)) {
        *(longlong **)(lVar17 + 0x2c8) = param_1;
        lVar6 = func_0x0001443f746c(&UNK_144bd4190,&UNK_14457b294);
        lVar5 = 0;
        while (lVar6 != 0) {
          lVar7 = func_0x0001443f746c(lVar6 + 2,&UNK_14457b294);
          lVar5 = lVar6;
          lVar6 = lVar7;
        }
        FUN_141d7e0a0(&plStack_130,lVar5 + 4,1);
        plVar1 = plStack_130;
        plVar9 = (longlong *)(lVar17 + 0x298);
        FUN_141f88ac0(&uStack_148,0);
        uStack_140 = (longlong *)0x0;
        FUN_141f88ac0(&uStack_148,param_1);
        uStack_140 = plVar1;
        cVar3 = func_0x000141d81700((ulonglong)plVar1 & 0xffffffff,0);
        if ((uStack_140._4_4_ != 0 || cVar3 == '\0') &&
           (lVar5 = func_0x000141f8b2c0(&uStack_148), lVar5 != 0)) {
          func_0x000141f6db10(lVar5,uStack_140);
        }
        FUN_1415283a0(plVar9);
        iVar20 = *(int *)(lVar17 + 0x2a0);
        *(int *)(lVar17 + 0x2a0) = iVar20 + 1;
        if (*(int *)(lVar17 + 0x2a4) < iVar20 + 1) {
          FUN_140813630(plVar9,iVar20);
        }
        puVar8 = (undefined4 *)((longlong)iVar20 * 0x10 + *plVar9);
        *puVar8 = (undefined4)uStack_148;
        puVar8[1] = uStack_148._4_4_;
        puVar8[2] = (int)uStack_140;
        puVar8[3] = uStack_140._4_4_;
        iVar20 = (int)param_1[0x5b];
        *(int *)(param_1 + 0x5b) = iVar20 + 1;
        if (*(int *)((longlong)param_1 + 0x2dc) < iVar20 + 1) {
          FUN_1408133f0(param_1 + 0x5a,iVar20);
        }
        *(longlong *)(param_1[0x5a] + (longlong)iVar20 * 8) = lVar17;
      }
    }
  }
  if (plStack_120 != (longlong *)0x0) {
    FUN_141ca4720(plStack_120);
  }
  auStack_138[0] = 0;
  FUN_141872470(param_1[0x5a],(int)param_1[0x5b],0,auStack_138);
  plVar19 = param_1 + 0xa0;
  iVar20 = (int)param_1[0xa1];
  *(int *)(param_1 + 0xa1) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x50c) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x72];
  iVar20 = (int)param_1[0xa1];
  *(int *)(param_1 + 0xa1) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x50c) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x73];
  iVar20 = (int)param_1[0xa1];
  *(int *)(param_1 + 0xa1) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x50c) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x74];
  iVar20 = (int)param_1[0xa1];
  *(int *)(param_1 + 0xa1) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x50c) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x75];
  iVar20 = (int)param_1[0xa1];
  *(int *)(param_1 + 0xa1) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x50c) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x76];
  plVar19 = param_1 + 0xa2;
  iVar20 = (int)param_1[0xa3];
  *(int *)(param_1 + 0xa3) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x51c) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x77];
  iVar20 = (int)param_1[0xa3];
  *(int *)(param_1 + 0xa3) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x51c) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x78];
  iVar20 = (int)param_1[0xa3];
  *(int *)(param_1 + 0xa3) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x51c) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x79];
  iVar20 = (int)param_1[0xa3];
  *(int *)(param_1 + 0xa3) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x51c) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x7a];
  iVar20 = (int)param_1[0xa3];
  *(int *)(param_1 + 0xa3) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x51c) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x7b];
  uStack_148 = (longlong *)0x0;
  uStack_140 = (longlong *)0x1;
  FUN_1408133f0(&uStack_148,0);
  *uStack_148 = param_1[0x82];
  lVar17 = (longlong)(int)uStack_140;
  iVar20 = (int)uStack_140 + 1;
  if (uStack_140._4_4_ < iVar20) {
    uVar12 = (ulonglong)uStack_140 & 0xffffffff;
    uStack_140._0_4_ = iVar20;
    FUN_1408133f0(&uStack_148,uVar12);
    iVar20 = (int)uStack_140;
  }
  uStack_148[lVar17] = param_1[0x83];
  uStack_140._0_4_ = iVar20 + 1;
  iVar16 = (int)uStack_140;
  if (uStack_140._4_4_ < (int)uStack_140) {
    FUN_1408133f0(&uStack_148,iVar20);
    iVar16 = (int)uStack_140;
  }
  uStack_148[iVar20] = param_1[0x84];
  uStack_140._0_4_ = iVar16 + 1;
  iVar20 = (int)uStack_140;
  if (uStack_140._4_4_ < (int)uStack_140) {
    FUN_1408133f0(&uStack_148,iVar16);
    iVar20 = (int)uStack_140;
  }
  uStack_148[iVar16] = param_1[0x85];
  uStack_140._0_4_ = iVar20 + 1;
  iVar16 = (int)uStack_140;
  if (uStack_140._4_4_ < (int)uStack_140) {
    FUN_1408133f0(&uStack_148,iVar20);
    iVar16 = (int)uStack_140;
  }
  uStack_148[iVar20] = param_1[0x86];
  uStack_140._0_4_ = iVar16 + 1;
  iVar20 = (int)uStack_140;
  if (uStack_140._4_4_ < (int)uStack_140) {
    FUN_1408133f0(&uStack_148,iVar16);
    iVar20 = (int)uStack_140;
  }
  uStack_148[iVar16] = param_1[0x87];
  uStack_140._0_4_ = iVar20 + 1;
  iVar16 = (int)uStack_140;
  if (uStack_140._4_4_ < (int)uStack_140) {
    FUN_1408133f0(&uStack_148,iVar20);
    iVar16 = (int)uStack_140;
  }
  uStack_148[iVar20] = param_1[0x88];
  uStack_140._0_4_ = iVar16 + 1;
  iVar20 = (int)uStack_140;
  if (uStack_140._4_4_ < (int)uStack_140) {
    FUN_1408133f0(&uStack_148,iVar16);
    iVar20 = (int)uStack_140;
  }
  uStack_148[iVar16] = param_1[0x89];
  uStack_140._0_4_ = iVar20 + 1;
  iVar16 = (int)uStack_140;
  if (uStack_140._4_4_ < (int)uStack_140) {
    FUN_1408133f0(&uStack_148,iVar20);
    iVar16 = (int)uStack_140;
  }
  uStack_148[iVar20] = param_1[0x8a];
  iVar20 = iVar16 + 1;
  uStack_140 = (longlong *)CONCAT44(uStack_140._4_4_,iVar20);
  if (uStack_140._4_4_ < iVar20) {
    FUN_1408133f0(&uStack_148,iVar16);
    iVar20 = (int)uStack_140;
  }
  plVar9 = uStack_148;
  uStack_148[iVar16] = param_1[0x8b];
  plVar19 = uStack_148 + iVar20;
  for (plVar13 = uStack_148; plVar13 != plVar19; plVar13 = plVar13 + 1) {
    plVar1 = (longlong *)*plVar13;
    FUN_141afe3b0(plVar1);
    (**(code **)(*plVar1 + 0x280))(plVar1,2);
  }
  plVar19 = param_1 + 0x9e;
  iVar20 = (int)param_1[0x9f];
  *(int *)(param_1 + 0x9f) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x4fc) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x67];
  iVar20 = (int)param_1[0x9f];
  *(int *)(param_1 + 0x9f) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x4fc) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x68];
  iVar20 = (int)param_1[0x9f];
  *(int *)(param_1 + 0x9f) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x4fc) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x69];
  iVar20 = (int)param_1[0x9f];
  *(int *)(param_1 + 0x9f) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x4fc) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x6a];
  iVar20 = (int)param_1[0x9f];
  *(int *)(param_1 + 0x9f) = iVar20 + 1;
  if (*(int *)((longlong)param_1 + 0x4fc) < iVar20 + 1) {
    FUN_1408133f0(plVar19,iVar20);
  }
  *(longlong *)(*plVar19 + (longlong)iVar20 * 8) = param_1[0x6b];
  plVar19 = (longlong *)*plVar19;
  plVar13 = plVar19 + (int)param_1[0x9f];
  plStack_130 = plVar13;
  if (plVar19 != plVar13) {
    uVar21 = uStack_128;
    do {
      lVar17 = *plVar19;
      if (lVar17 != 0) {
        iVar20 = *(int *)(lVar17 + 0xc);
        if (iVar20 < iRam00000001461958d4) {
          uVar15 = iVar20 >> 0x1f & 0xffff;
          uVar4 = iVar20 + uVar15;
          lVar5 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                  (longlong)(int)((uVar4 & 0xffff) - uVar15) * 0x18;
          plVar13 = plStack_130;
        }
        else {
          lVar5 = 0;
        }
        if ((*(uint *)(lVar5 + 8) >> 0x1d & 1) == 0) {
          uStack_108 = FUN_14189c8d0;
          uStack_100 = uStack_100 & 0xffffffff00000000;
          plVar13 = (longlong *)(lVar17 + 0x378);
          plStack_120 = (longlong *)0x0;
          iStack_118 = 0;
          uStack_e8 = CONCAT44(uStack_e8._4_4_,uVar21) | 1;
          plVar9 = (longlong *)FUN_141cb53c0(0,0x30);
          iStack_118 = 3;
          plStack_120 = plVar9;
          if (plVar9 != (longlong *)0x0) {
            *plVar9 = (longlong)&UNK_1444f7988;
            lVar5 = func_0x000141c467c0();
            plVar9[2] = lVar5;
            *plVar9 = (longlong)&UNK_144519d68;
            FUN_141f88ac0(plVar9 + 3,param_1);
            *(undefined4 *)(plVar9 + 4) = (undefined4)uStack_108;
            *(undefined4 *)((longlong)plVar9 + 0x24) = uStack_108._4_4_;
            *(undefined4 *)(plVar9 + 5) = (undefined4)uStack_100;
            *(undefined4 *)((longlong)plVar9 + 0x2c) = uStack_100._4_4_;
            FUN_140807ca0(plVar13,1);
            (**(code **)(*plVar9 + 0x38))(plVar9,auStack_e0);
            uStack_128 = *(uint *)(lVar17 + 0x380);
            *(uint *)(lVar17 + 0x380) = uStack_128 + 1;
            if (*(int *)(lVar17 + 900) < (int)(uStack_128 + 1)) {
              FUN_140813630(plVar13,uStack_128);
            }
            puVar10 = (undefined8 *)((longlong)(int)uStack_128 * 0x10 + *plVar13);
            *puVar10 = plVar9;
            *(undefined4 *)(puVar10 + 1) = 3;
          }
          uVar21 = uVar21 & 0xfffffffe;
          FUN_141590a70(lVar17);
          plVar13 = plStack_130;
        }
      }
      plVar19 = plVar19 + 1;
    } while (plVar19 != plVar13);
    plVar9 = uStack_148;
  }
  ppuStack_c8 = (undefined **)0x0;
  uStack_b0 = param_1;
  puStack_b8 = &UNK_144501cc0;
  pcStack_d8 = (code *)&UNK_141875430;
  lVar17 = param_1[0x60];
  ppcVar11 = (code **)(lVar17 + 0x2a0);
  if (ppcVar11 != &pcStack_d8) {
    pcStack_d8 = *ppcVar11;
    uVar18 = *(undefined8 *)(lVar17 + 0x2a8);
    ppuStack_c8 = *(undefined ***)(lVar17 + 0x2b0);
    uVar2 = *(undefined8 *)(lVar17 + 0x2b8);
    puStack_b8 = *(undefined **)(lVar17 + 0x2c0);
    plVar19 = *(longlong **)(lVar17 + 0x2c8);
    uVar12 = *(ulonglong *)(lVar17 + 0x2d0);
    plVar13 = *(longlong **)(lVar17 + 0x2d8);
    *ppcVar11 = (code *)&UNK_141875430;
    *(undefined8 *)(lVar17 + 0x2a8) = uStack_d0;
    *(undefined8 *)(lVar17 + 0x2b0) = 0;
    *(undefined8 *)(lVar17 + 0x2b8) = uStack_c0;
    uStack_b0._0_4_ = SUB84(param_1,0);
    uStack_b0._4_4_ = (undefined4)((ulonglong)param_1 >> 0x20);
    *(undefined4 *)(lVar17 + 0x2c0) = 0x44501cc0;
    *(undefined4 *)(lVar17 + 0x2c4) = 1;
    *(undefined4 *)(lVar17 + 0x2c8) = (undefined4)uStack_b0;
    *(undefined4 *)(lVar17 + 0x2cc) = uStack_b0._4_4_;
    *(ulonglong *)(lVar17 + 0x2d0) = uStack_a8;
    *(longlong **)(lVar17 + 0x2d8) = uStack_a0;
    uStack_b0 = plVar19;
    uStack_a8 = uVar12;
    uStack_a0 = plVar13;
    uStack_d0 = uVar18;
    uStack_c0 = uVar2;
  }
  if (pcStack_d8 != (code *)0x0) {
    ppuVar14 = &puStack_b8;
    if (ppuStack_c8 != (undefined **)0x0) {
      ppuVar14 = ppuStack_c8;
    }
    (**(code **)(*ppuVar14 + 0x10))();
  }
  FUN_1418a0d60(param_1);
  uVar12 = FUN_1414e04a0(param_1);
  if ((uVar12 != 0) &&
     ((*(char *)(uVar12 + 0x178) == '\x02' ||
      ((*(char *)(uVar12 + 0x178) == '\x05' &&
       (lVar17 = func_0x000141445db0(param_1), *(char *)(lVar17 + 0x1f2) == '\0')))))) {
    uStack_e8 = 0;
    FUN_141f88ac0(&plStack_130,param_1);
    uStack_108 = (code *)plStack_130;
    ppuStack_c8 = (undefined **)0x0;
    uStack_b0 = plStack_130;
    puStack_b8 = &UNK_144501d60;
    pcStack_d8 = FUN_141875440;
    uStack_100 = uVar12;
    plStack_f8 = param_1;
    uStack_a8 = uVar12;
    uStack_a0 = param_1;
    lVar17 = (**(code **)(*param_1 + 0x160))(param_1);
    if (*(longlong *)(lVar17 + 0x180) == 0) {
      uVar18 = *(undefined8 *)(lVar17 + 0x368);
    }
    else {
      uVar18 = *(undefined8 *)(*(longlong *)(lVar17 + 0x180) + 0xd0);
    }
    puStack_98 = (undefined8 *)0x0;
    iStack_90 = 0;
    FUN_141f88ac0(auStack_88,0);
    uStack_80 = 0;
    pcStack_78 = pcStack_d8;
    ppuStack_68 = ppuStack_c8;
    ppuStack_c8 = (undefined **)0x0;
    puStack_58 = puStack_b8;
    plStack_50 = uStack_b0;
    uStack_48 = (undefined4)uStack_a8;
    uStack_44 = uStack_a8._4_4_;
    uStack_40 = (undefined4)uStack_a0;
    uStack_3c = uStack_a0._4_4_;
    pcStack_d8 = (code *)0x0;
    uStack_150 = 0xbf800000;
    uStack_158 = 0;
    FUN_1439f21d0(uVar18,&uStack_e8,&puStack_98,0x3e99999a);
    if (pcStack_78 != (code *)0x0) {
      ppuVar14 = &puStack_58;
      if (ppuStack_68 != (undefined **)0x0) {
        ppuVar14 = ppuStack_68;
      }
      (**(code **)(*ppuVar14 + 0x10))();
    }
    if ((iStack_90 != 0) && (puStack_98 != (undefined8 *)0x0)) {
      (**(code **)*puStack_98)(puStack_98,0);
      if (puStack_98 != (undefined8 *)0x0) {
        puStack_98 = (undefined8 *)FUN_141cb53c0(puStack_98,0,0);
      }
      iStack_90 = 0;
    }
    if ((iStack_90 != 0) && (puStack_98 != (undefined8 *)0x0)) {
      (**(code **)*puStack_98)(puStack_98,0);
      if (puStack_98 != (undefined8 *)0x0) {
        puStack_98 = (undefined8 *)FUN_141cb53c0(puStack_98,0,0);
      }
      iStack_90 = 0;
    }
    if (puStack_98 != (undefined8 *)0x0) {
      FUN_141ca4720();
    }
    if (pcStack_d8 != (code *)0x0) {
      ppuVar14 = &puStack_b8;
      if (ppuStack_c8 != (undefined **)0x0) {
        ppuVar14 = ppuStack_c8;
      }
      (**(code **)(*ppuVar14 + 0x10))();
    }
  }
  uStack_108 = (code *)&UNK_1418915a0;
  uStack_100 = uStack_100 & 0xffffffff00000000;
  lVar5 = func_0x0001443f746c(&UNK_144bd4200,&UNK_14457b294);
  lVar17 = 0;
  while (lVar5 != 0) {
    lVar6 = func_0x0001443f746c(lVar5 + 2,&UNK_14457b294);
    lVar17 = lVar5;
    lVar5 = lVar6;
  }
  FUN_141d7e0a0(&plStack_130,lVar17 + 4,1);
  FUN_14156f560(param_1[0x56] + 0x2d8,param_1,&uStack_108,plStack_130);
  FUN_141a66420(param_1);
  (**(code **)(*(longlong *)param_1[0x7d] + 0x280))((longlong *)param_1[0x7d],2);
  (**(code **)(*(longlong *)param_1[0x60] + 0x280))((longlong *)param_1[0x60],2);
  (**(code **)(*(longlong *)param_1[0x61] + 0x280))((longlong *)param_1[0x61],1);
  lVar5 = func_0x0001443f746c(&UNK_144bd4260,&UNK_14457b294);
  lVar17 = 0;
  while (lVar6 = lVar5, lVar6 != 0) {
    lVar5 = func_0x0001443f746c(lVar6 + 2,&UNK_14457b294);
    lVar17 = lVar6;
  }
  FUN_141d7e0a0(&plStack_130,lVar17 + 4,1);
  plVar13 = plStack_130;
  plVar19 = param_1 + 0xc9;
  FUN_141f88ac0(plVar19,param_1);
  param_1[0xca] = (longlong)plVar13;
  cVar3 = func_0x000141d81700((ulonglong)plVar13 & 0xffffffff,0);
  if ((*(int *)((longlong)param_1 + 0x654) != 0 || cVar3 == '\0') &&
     (lVar17 = func_0x000141f8b2c0(plVar19), lVar17 != 0)) {
    func_0x000141f6db10(lVar17,param_1[0xca]);
  }
  uStack_108 = (code *)*plVar19;
  uStack_100 = param_1[0xca];
  FUN_14313d7a0(param_1,param_1[0x8d],&uStack_108);
  *(undefined1 *)(param_1 + 200) = 0;
  FUN_141c51560(&uStack_108,&UNK_144bd42c0);
  FUN_1436b7300(param_1,&uStack_108,0);
  if (uStack_108 != (code *)0x0) {
    FUN_141ca4720();
  }
  *(undefined1 *)((longlong)param_1 + 0x53a) = 0;
  *(undefined4 *)((longlong)param_1 + 0x644) = 0xffffffff;
  (**(code **)(*(longlong *)param_1[0x5e] + 0x280))((longlong *)param_1[0x5e],1);
  (**(code **)(*(longlong *)param_1[0x5d] + 0x280))((longlong *)param_1[0x5d],1);
  (**(code **)(*(longlong *)param_1[0x92] + 0x280))((longlong *)param_1[0x92],1);
  *(undefined1 *)(param_1 + 0xcc) = 0;
  if (plVar9 != (longlong *)0x0) {
    FUN_141ca4720(plVar9);
  }
  FUN_1443f1b00(uStack_30 ^ (ulonglong)auStack_178);
  return;
}


