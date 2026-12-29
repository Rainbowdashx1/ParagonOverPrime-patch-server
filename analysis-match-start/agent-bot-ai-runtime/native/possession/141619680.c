// Entry: 141619680
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141619680(longlong *param_1)

{
  short sVar1;
  short sVar2;
  int iVar3;
  longlong *plVar4;
  longlong *plVar5;
  ulonglong uVar6;
  char cVar7;
  uint uVar8;
  int iVar9;
  short *psVar10;
  longlong *plVar11;
  longlong *plVar12;
  longlong lVar13;
  float *pfVar14;
  longlong lVar15;
  longlong lVar16;
  undefined8 *puVar17;
  undefined8 uVar18;
  uint uVar19;
  float unaff_EBP;
  longlong lVar20;
  int iVar21;
  longlong lVar22;
  bool bVar23;
  float fVar24;
  float fVar25;
  float fVar26;
  float fVar27;
  float fVar28;
  float fVar29;
  float afStackX_8 [2];
  float in_stack_00000010;
  ushort uVar30;
  undefined1 auStack_d8 [8];
  undefined8 uStack_d0;
  float fStack_c8;
  longlong lStack_c0;
  undefined8 uStack_b8;
  undefined1 *puStack_50;
  
  puStack_50 = (undefined1 *)0x14161968f;
  FUN_143d985d0();
  puStack_50 = (undefined1 *)0x141619697;
  FUN_141610bb0(param_1);
  puStack_50 = (undefined1 *)0x14161969f;
  FUN_1415f2310(param_1);
  if ((int)param_1[0x7a] != 0) {
    puStack_50 = (undefined1 *)0x1416196bd;
    lVar16 = (**(code **)(*param_1 + 0x160))(param_1);
    fVar24 = *(float *)(lVar16 + 0x5a0);
    iVar21 = (int)param_1[0x7a] + -1;
    if (-1 < iVar21) {
      lVar20 = (longlong)iVar21 * 0x14;
      lVar22 = (longlong)(int)param_1[0x7a] * 0x14;
      lVar16 = lVar20;
      do {
        lVar15 = param_1[0x79];
        if (*(float *)(lVar15 + 0x10 + lVar20) + *(float *)(param_1 + 0x6c) < fVar24) {
          iVar3 = (int)param_1[0x7a];
          iVar9 = (iVar3 - iVar21) + -1;
          if (iVar9 != 0) {
            puStack_50 = (undefined1 *)0x141619740;
            func_0x0001443f745a(lVar15 + lVar16,lVar22 + lVar15,(longlong)iVar9 * 0x14);
            iVar3 = (int)param_1[0x7a];
          }
          *(int *)(param_1 + 0x7a) = iVar3 + -1;
          puStack_50 = &LAB_14161975b;
          FUN_140f49400(param_1 + 0x79);
        }
        lVar22 = lVar22 + -0x14;
        lVar16 = lVar16 + -0x14;
        lVar20 = lVar20 + -0x14;
        iVar21 = iVar21 + -1;
        in_stack_00000010 = unaff_EBP;
      } while (-1 < iVar21);
    }
  }
  if (0.0 < *(float *)((longlong)param_1 + 0x46c)) {
    puStack_50 = (undefined1 *)0x1416197a1;
    lVar16 = (**(code **)(*param_1 + 0x160))(param_1);
    if (*(float *)(param_1 + 0x8d) + *(float *)((longlong)param_1 + 0x46c) <
        *(float *)(lVar16 + 0x5a0)) {
      if (param_1[0x5c] != 0) {
        puStack_50 = (undefined1 *)0x1416197e3;
        FUN_141d7df70(afStackX_8,&UNK_144ba6738,1);
        puStack_50 = (undefined1 *)0x1416197fb;
        FUN_143d8a9f0(*(undefined8 *)(param_1[0x5c] + 0xb8),afStackX_8);
        puStack_50 = (undefined1 *)0x141619812;
        puVar17 = (undefined8 *)FUN_141d7df70(afStackX_8,&UNK_144ba6898,1);
        puStack_50 = (undefined1 *)0x14161981d;
        lVar16 = FUN_1415fa300(param_1,*puVar17);
        if (lVar16 != 0) {
          puStack_50 = (undefined1 *)0x14161982d;
          uVar18 = func_0x000141445560(param_1);
          puStack_50 = &LAB_141619838;
          FUN_14144c460(uVar18,lVar16);
        }
      }
      *(undefined4 *)((longlong)param_1 + 0x46c) = 0xbf800000;
    }
  }
  lVar20 = param_1[0x67];
  lVar16 = 0;
  if (lVar20 == 0) {
LAB_1415f8733:
    FUN_141603cb0(param_1);
    lVar20 = param_1[0x67];
    if (lVar20 == 0) {
      return;
    }
  }
  else {
    iVar21 = *(int *)(lVar20 + 0xc);
    if (iVar21 < _DAT_1461958d4) {
      uVar19 = iVar21 >> 0x1f & 0xffff;
      uVar8 = iVar21 + uVar19;
      lVar22 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
               (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
    }
    else {
      lVar22 = 0;
    }
    if ((*(uint *)(lVar22 + 8) >> 0x1d & 1) != 0) goto LAB_1415f8733;
  }
  iVar21 = *(int *)(lVar20 + 0xc);
  if (iVar21 < _DAT_1461958d4) {
    uVar19 = iVar21 >> 0x1f & 0xffff;
    uVar8 = iVar21 + uVar19;
    lVar20 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
             (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
  }
  else {
    lVar20 = 0;
  }
  if ((*(uint *)(lVar20 + 8) >> 0x1d & 1) != 0) {
    return;
  }
  lVar20 = param_1[0x5c];
  if (lVar20 == 0) {
    return;
  }
  iVar21 = *(int *)(lVar20 + 0xc);
  if (iVar21 < _DAT_1461958d4) {
    uVar19 = iVar21 >> 0x1f & 0xffff;
    uVar8 = iVar21 + uVar19;
    lVar22 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
             (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
  }
  else {
    lVar22 = 0;
  }
  if ((*(uint *)(lVar22 + 8) >> 0x1d & 1) != 0) {
    return;
  }
  lVar22 = FUN_143e07bf0();
  if (*(int *)(*(longlong *)(lVar20 + 0x10) + 0x38) < *(int *)(lVar22 + 0x38)) {
    return;
  }
  if (*(longlong *)
       (*(longlong *)(*(longlong *)(lVar20 + 0x10) + 0x30) + (longlong)*(int *)(lVar22 + 0x38) * 8)
      != lVar22 + 0x30) {
    return;
  }
  if (*(int *)(lVar20 + 0x110) == 0) {
    return;
  }
  lVar22 = *(longlong *)
            ((ulonglong)*(ushort *)(lVar20 + 0x270) * 0x58 + 8 + *(longlong *)(lVar20 + 0x108));
  if (lVar22 == 0) {
    return;
  }
  iVar21 = *(int *)(lVar22 + 0xc);
  if (iVar21 < _DAT_1461958d4) {
    uVar19 = iVar21 >> 0x1f & 0xffff;
    uVar8 = iVar21 + uVar19;
    lVar15 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
             (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
  }
  else {
    lVar15 = 0;
  }
  if ((*(uint *)(lVar15 + 8) >> 0x1d & 1) != 0) {
    return;
  }
  lStack_c0 = 0;
  uStack_b8 = 0;
  FUN_140813ba0(&lStack_c0,0xb);
  iVar21 = (int)(float)uStack_b8 + 0xb;
  uStack_b8 = CONCAT44(uStack_b8._4_4_,iVar21);
  if (uStack_b8._4_4_ < iVar21) {
    FUN_1408136b0(&lStack_c0);
    iVar21 = (int)(float)uStack_b8;
  }
  lVar15 = lStack_c0;
  uVar30 = 0;
  FUN_1408b88b0(lStack_c0,0xb,&UNK_144ba6610,0xb,0x3f);
  puVar17 = (undefined8 *)FUN_143d89780(lVar22,&uStack_d0);
  iVar3 = *(int *)(puVar17 + 1);
  if (iVar3 == iVar21) {
    if (iVar3 < 2) {
      bVar23 = true;
    }
    else {
      psVar10 = (short *)*puVar17;
      lVar22 = lVar15 - (longlong)psVar10;
      do {
        sVar1 = *psVar10;
        sVar2 = *(short *)((longlong)psVar10 + lVar22);
        if (sVar1 != sVar2) break;
        psVar10 = psVar10 + 1;
      } while (sVar2 != 0);
      bVar23 = sVar1 == sVar2;
    }
  }
  else {
    bVar23 = iVar3 + iVar21 == 1;
  }
  if (uStack_d0 != 0) {
    FUN_141ca4720();
  }
  if (lVar15 != 0) {
    FUN_141ca4720(lVar15);
  }
  if (!bVar23) {
    return;
  }
  FUN_141d7df70(auStack_d8,&UNK_144b96ff8,1);
  plVar11 = (longlong *)FUN_143d8aed0(*(undefined8 *)(param_1[0x5c] + 0xb8),auStack_d8);
  if (plVar11 == (longlong *)0x0) {
    return;
  }
  lVar22 = FUN_143a80810();
  if (*(int *)(plVar11[2] + 0x38) < *(int *)(lVar22 + 0x38)) {
    return;
  }
  if (*(longlong *)(*(longlong *)(plVar11[2] + 0x30) + (longlong)*(int *)(lVar22 + 0x38) * 8) !=
      lVar22 + 0x30) {
    return;
  }
  plVar4 = *(longlong **)(param_1[0x5c] + 0xc0);
  if (plVar4 == (longlong *)0x0) {
    return;
  }
  lVar22 = FUN_141baed60();
  if (*(int *)(plVar4[2] + 0x38) < *(int *)(lVar22 + 0x38)) {
    return;
  }
  if (*(longlong *)(*(longlong *)(plVar4[2] + 0x30) + (longlong)*(int *)(lVar22 + 0x38) * 8) !=
      lVar22 + 0x30) {
    return;
  }
  plVar5 = (longlong *)plVar4[0x4a];
  if (plVar5 == (longlong *)0x0) {
    return;
  }
  lVar22 = FUN_141acdb40();
  if (*(int *)(plVar5[2] + 0x38) < *(int *)(lVar22 + 0x38)) {
    return;
  }
  if (*(longlong *)(*(longlong *)(plVar5[2] + 0x30) + (longlong)*(int *)(lVar22 + 0x38) * 8) !=
      lVar22 + 0x30) {
    return;
  }
  iVar21 = *(int *)((longlong)plVar5 + 0xc);
  if (iVar21 < _DAT_1461958d4) {
    uVar19 = iVar21 >> 0x1f & 0xffff;
    uVar8 = iVar21 + uVar19;
    lVar22 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
             (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
  }
  else {
    lVar22 = 0;
  }
  if ((*(uint *)(lVar22 + 8) >> 0x1d & 1) == 0) {
    plVar12 = (longlong *)(**(code **)(*plVar5 + 0x638))(plVar5);
    cVar7 = (**(code **)(*plVar12 + 0x568))(plVar12);
    if (cVar7 != '\0') {
      lVar22 = plVar5[0x51];
      lVar15 = plVar5[0x50];
      if (lVar22 != 0) {
        iVar21 = *(int *)(lVar22 + 0xc);
        if (iVar21 < _DAT_1461958d4) {
          uVar19 = iVar21 >> 0x1f & 0xffff;
          uVar8 = iVar21 + uVar19;
          lVar13 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
                   (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
        }
        else {
          lVar13 = 0;
        }
        if (((*(uint *)(lVar13 + 8) >> 0x1d & 1) == 0) && (lVar15 != 0)) {
          iVar21 = *(int *)(lVar15 + 0xc);
          if (iVar21 < _DAT_1461958d4) {
            uVar19 = iVar21 >> 0x1f & 0xffff;
            uVar8 = iVar21 + uVar19;
            lVar13 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
                     (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
          }
          else {
            lVar13 = 0;
          }
          if ((*(uint *)(lVar13 + 8) >> 0x1d & 1) == 0) {
            *(undefined8 *)(lVar22 + 0xc4) = 0;
            *(undefined4 *)(lVar22 + 0xcc) = *(undefined4 *)(lVar22 + 0xcc);
            uStack_b8 = CONCAT44(uStack_b8._4_4_,*(undefined4 *)(lVar15 + 0x148));
            *(undefined8 *)(lVar15 + 0x140) = 0;
            *(undefined4 *)(lVar15 + 0x148) = *(undefined4 *)(lVar15 + 0x148);
          }
        }
      }
      (**(code **)(*plVar4 + 0x728))(plVar4);
      FUN_143d94720(lVar20,1);
    }
  }
  afStackX_8[0]._0_1_ = 2;
  fVar24 = (float)FUN_1415cc0e0(plVar5,afStackX_8);
  afStackX_8[0] = (float)CONCAT31(afStackX_8[0]._1_3_,3);
  fVar25 = (float)FUN_1415cc0e0(plVar5,afStackX_8);
  lVar22 = FUN_141c1e5a0();
  if ((*(int *)(plVar11[2] + 0x38) < *(int *)(lVar22 + 0x38)) ||
     (*(longlong *)(*(longlong *)(plVar11[2] + 0x30) + (longlong)*(int *)(lVar22 + 0x38) * 8) !=
      lVar22 + 0x30)) {
    plVar12 = (longlong *)0x0;
LAB_1415f8c79:
    lVar22 = plVar5[0x26];
    if (lVar22 == 0) {
      lStack_c0 = _DAT_146106cf0;
      fStack_c8 = _DAT_146106cf8;
    }
    else {
      lStack_c0 = *(longlong *)(lVar22 + 0x1d0);
      fStack_c8 = *(float *)(lVar22 + 0x1d8);
    }
    lVar15 = lStack_c0;
    uStack_d0 = lStack_c0;
    lVar22 = plVar11[0x26];
    if (lVar22 == 0) {
      lStack_c0 = _DAT_146106cf0;
      uStack_b8._0_4_ = _DAT_146106cf8;
    }
    else {
      lStack_c0 = *(longlong *)(lVar22 + 0x1d0);
      uStack_b8._0_4_ = *(float *)(lVar22 + 0x1d8);
    }
    uStack_d0._0_4_ = (float)lVar15;
    uStack_d0._4_4_ = (float)((ulonglong)lVar15 >> 0x20);
    fVar26 = fStack_c8 - (float)uStack_b8;
    fVar28 = (float)uStack_d0 - (float)lStack_c0;
    fVar29 = uStack_d0._4_4_ - (float)((ulonglong)lStack_c0 >> 0x20);
    uStack_d0 = lVar15;
    (**(code **)(*plVar11 + 0x570))(plVar11,afStackX_8,auStack_d8 + 0xf0);
    fVar27 = afStackX_8[0];
    (**(code **)(*plVar5 + 0x570))(plVar5,auStack_d8 + 0xe8,auStack_d8 + 0xf8);
    fVar27 = SQRT(fVar29 * fVar29 + fVar28 * fVar28 + fVar26 * fVar26) -
             (in_stack_00000010 + fVar27);
  }
  else {
    iVar21 = *(int *)((longlong)plVar11 + 0xc);
    if (iVar21 < _DAT_1461958d4) {
      uVar19 = iVar21 >> 0x1f & 0xffff;
      uVar8 = iVar21 + uVar19;
      lVar22 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
               (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
    }
    else {
      lVar22 = 0;
    }
    plVar12 = plVar11;
    if ((*(uint *)(lVar22 + 8) >> 0x1d & 1) != 0) goto LAB_1415f8c79;
    lVar22 = FUN_141c30140();
    if ((*(int *)(lVar22 + 0x38) <= *(int *)(plVar11[2] + 0x38)) &&
       (*(longlong *)(*(longlong *)(plVar11[2] + 0x30) + (longlong)*(int *)(lVar22 + 0x38) * 8) ==
        lVar22 + 0x30)) goto LAB_1415f8c79;
    lVar22 = plVar5[0x26];
    if (lVar22 == 0) {
      lStack_c0 = _DAT_146106cf0;
      uStack_b8._0_4_ = _DAT_146106cf8;
    }
    else {
      lStack_c0 = *(longlong *)(lVar22 + 0x1d0);
      uStack_b8._0_4_ = *(float *)(lVar22 + 0x1d8);
    }
    lVar22 = lStack_c0;
    fVar27 = (float)lStack_c0;
    uVar6 = (ulonglong)lStack_c0 >> 0x20;
    pfVar14 = (float *)FUN_1415cc920(plVar11,&uStack_d0);
    fVar27 = fVar27 - *pfVar14;
    fVar28 = (float)uVar6 - pfVar14[1];
    fVar26 = (float)uStack_b8 - pfVar14[2];
    lStack_c0 = lVar22;
    (**(code **)(*plVar5 + 0x570))(plVar5,afStackX_8,auStack_d8 + 0xe8);
    fVar27 = SQRT(fVar28 * fVar28 + fVar27 * fVar27 + fVar26 * fVar26) - afStackX_8[0];
  }
  lVar22 = plVar5[0xf3];
  if (lVar22 == 0) goto LAB_1415f9237;
  iVar21 = *(int *)(lVar22 + 0xc);
  if (iVar21 < _DAT_1461958d4) {
    uVar19 = iVar21 >> 0x1f & 0xffff;
    uVar8 = iVar21 + uVar19;
    lVar15 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
             (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
  }
  else {
    lVar15 = 0;
  }
  if ((*(uint *)(lVar15 + 8) >> 0x1d & 1) != 0) goto LAB_1415f9237;
  if (fVar24 < fVar27) {
LAB_1415f8edc:
    afStackX_8[0] = (float)((uint)afStackX_8[0] & 0xffffff00);
  }
  else {
    cVar7 = FUN_141704270(lVar22,plVar11);
    afStackX_8[0] = (float)CONCAT31(afStackX_8[0]._1_3_,1);
    if (cVar7 == '\0') goto LAB_1415f8edc;
  }
  if ((fVar27 <= fVar25) && (cVar7 = FUN_141704270(plVar5[0xf3],plVar11), cVar7 != '\0')) {
    cVar7 = FUN_1416065d0(plVar4,plVar11,0);
    if (cVar7 == '\0') {
      return;
    }
    cVar7 = FUN_141621260(param_1,3,plVar11);
    if (cVar7 != '\0') {
      FUN_143d94720(lVar20,1);
    }
  }
  if (afStackX_8[0]._0_1_ == '\0') goto LAB_1415f9237;
  lVar15 = FUN_141c1f560();
  lVar22 = plVar11[2];
  if ((*(int *)(lVar22 + 0x38) < *(int *)(lVar15 + 0x38)) ||
     (*(longlong *)(*(longlong *)(lVar22 + 0x30) + (longlong)*(int *)(lVar15 + 0x38) * 8) !=
      lVar15 + 0x30)) {
LAB_1415f8fc2:
    if (plVar12 == (longlong *)0x0) {
LAB_1415f9019:
      uVar30 = uVar30 & 0xff00;
      FUN_143395380(plVar11,CONCAT71((int7)((ulonglong)lVar22 >> 8),1),&uStack_d0,&lStack_c0,uVar30)
      ;
      fVar24 = (float)uStack_b8 * 0.5;
      goto LAB_1415f903c;
    }
    iVar21 = *(int *)((longlong)plVar12 + 0xc);
    if (iVar21 < _DAT_1461958d4) {
      uVar19 = iVar21 >> 0x1f & 0xffff;
      uVar8 = iVar21 + uVar19;
      lVar22 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8);
      lVar15 = lVar22 + (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
    }
    else {
      lVar15 = 0;
    }
    if ((*(uint *)(lVar15 + 8) >> 0x1d & 1) != 0) goto LAB_1415f9019;
    lVar22 = FUN_1415cc920(plVar12,&lStack_c0);
    fVar24 = *(float *)(lVar22 + 8);
    bVar23 = true;
  }
  else {
    iVar21 = *(int *)((longlong)plVar11 + 0xc);
    if (iVar21 < _DAT_1461958d4) {
      uVar19 = iVar21 >> 0x1f & 0xffff;
      uVar8 = iVar21 + uVar19;
      lVar22 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8);
      lVar15 = lVar22 + (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
    }
    else {
      lVar15 = 0;
    }
    if ((*(uint *)(lVar15 + 8) >> 0x1d & 1) != 0) goto LAB_1415f8fc2;
    fVar24 = *(float *)(plVar11[0x52] + 0x1e8) * *(float *)(plVar11[0x52] + 0x468);
LAB_1415f903c:
    bVar23 = false;
  }
  lVar22 = FUN_141c1f560();
  if ((*(int *)(plVar5[2] + 0x38) < *(int *)(lVar22 + 0x38)) ||
     (*(longlong *)(*(longlong *)(plVar5[2] + 0x30) + (longlong)*(int *)(lVar22 + 0x38) * 8) !=
      lVar22 + 0x30)) {
LAB_1415f90c0:
    lVar15 = FUN_141c1e5a0();
    lVar22 = plVar5[2];
    if ((*(int *)(lVar15 + 0x38) <= *(int *)(lVar22 + 0x38)) &&
       (*(longlong *)(*(longlong *)(lVar22 + 0x30) + (longlong)*(int *)(lVar15 + 0x38) * 8) ==
        lVar15 + 0x30)) {
      iVar21 = *(int *)((longlong)plVar5 + 0xc);
      if (iVar21 < _DAT_1461958d4) {
        uVar19 = iVar21 >> 0x1f & 0xffff;
        uVar8 = iVar21 + uVar19;
        lVar16 = (longlong)(int)((uVar8 & 0xffff) - uVar19);
        lVar22 = lVar16 * 3;
        lVar16 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) + lVar16 * 0x18;
      }
      if ((*(uint *)(lVar16 + 8) >> 0x1d & 1) == 0) {
        uStack_b8._0_4_ = *(float *)(plVar5[0x45] + 0x1e8) * *(float *)(plVar5[0x45] + 0x468);
        goto LAB_1415f915f;
      }
    }
    FUN_143395380(plVar5,CONCAT71((int7)((ulonglong)lVar22 >> 8),1),&uStack_d0,&lStack_c0,
                  uVar30 & 0xff00);
    uStack_b8._0_4_ = (float)uStack_b8 * 0.5;
  }
  else {
    iVar21 = *(int *)((longlong)plVar5 + 0xc);
    if (iVar21 < _DAT_1461958d4) {
      uVar19 = iVar21 >> 0x1f & 0xffff;
      uVar8 = iVar21 + uVar19;
      lVar22 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
               (longlong)(int)((uVar8 & 0xffff) - uVar19) * 0x18;
    }
    else {
      lVar22 = 0;
    }
    if ((*(uint *)(lVar22 + 8) >> 0x1d & 1) != 0) goto LAB_1415f90c0;
    uStack_b8._0_4_ = *(float *)(plVar5[0x52] + 0x1e8) * *(float *)(plVar5[0x52] + 0x468);
  }
LAB_1415f915f:
  if (!bVar23) {
    fVar25 = _DAT_146106cf8;
    if (plVar11[0x26] != 0) {
      fVar25 = *(float *)(plVar11[0x26] + 0x1d8);
    }
    fVar24 = fVar25 - fVar24;
  }
  lVar16 = plVar5[0x26];
  if (lVar16 == 0) {
    lStack_c0 = _DAT_146106cf0;
    fStack_c8 = _DAT_146106cf8;
  }
  else {
    lStack_c0 = *(longlong *)(lVar16 + 0x1d0);
    fStack_c8 = *(float *)(lVar16 + 0x1d8);
  }
  fVar24 = ABS((fStack_c8 - (float)uStack_b8) - fVar24);
  uStack_b8._0_4_ = fStack_c8;
  if (fVar24 < *(float *)((longlong)plVar5 + 0x984) ||
      fVar24 == *(float *)((longlong)plVar5 + 0x984)) {
    (**(code **)(*plVar4 + 0x728))(plVar4);
    FUN_143d94720(lVar20,1);
  }
LAB_1415f9237:
  afStackX_8[0] = (float)CONCAT31(afStackX_8[0]._1_3_,5);
  cVar7 = FUN_1415ced60(plVar5,afStackX_8);
  if (cVar7 != '\0') {
    FUN_143d94720(lVar20,1);
  }
  afStackX_8[0] = (float)CONCAT31(afStackX_8[0]._1_3_,2);
  cVar7 = FUN_1415ced60(plVar5,afStackX_8);
  if (cVar7 != '\0') {
    FUN_143d94720(lVar20,2);
  }
  return;
}


