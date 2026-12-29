// Function: FUN_141897ec0
// Entry: 141897ec0
// Status: ok

void FUN_141897ec0(longlong *param_1,longlong *param_2)

{
  longlong *plVar1;
  code *pcVar2;
  char cVar3;
  undefined1 uVar4;
  uint uVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong lVar8;
  undefined8 *puVar9;
  longlong lVar10;
  longlong lVar11;
  int iVar12;
  ulonglong uVar13;
  uint uVar14;
  undefined7 uVar15;
  longlong *plVar16;
  undefined **ppuVar17;
  longlong **pplVar18;
  uint uVar19;
  uint *puVar20;
  uint uVar21;
  bool bVar22;
  longlong **pplStackX_10;
  longlong **pplStackX_18;
  longlong *plStackX_20;
  longlong *plStack_158;
  ulonglong uStack_150;
  undefined8 uStack_148;
  undefined8 uStack_140;
  undefined8 uStack_138;
  int iStack_130;
  uint uStack_12c;
  uint *puStack_128;
  undefined4 uStack_120;
  uint uStack_11c;
  int iStack_118;
  undefined4 uStack_114;
  longlong *plStack_110;
  undefined *puStack_108;
  longlong lStack_100;
  undefined8 uStack_f8;
  undefined4 uStack_f0;
  longlong lStack_e8;
  ulonglong uStack_e0;
  undefined8 uStack_d8;
  undefined8 uStack_c8;
  undefined *puStack_c0;
  undefined8 uStack_b8;
  int iStack_b0;
  undefined4 uStack_ac;
  undefined4 uStack_a8;
  longlong lStack_a0;
  int iStack_98;
  undefined4 uStack_94;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  undefined **ppuStack_88;
  ulonglong uStack_80;
  undefined8 uStack_78;
  int iStack_70;
  uint uStack_6c;
  uint *puStack_68;
  undefined8 uStack_60;
  undefined8 uStack_58;
  
  if (param_2 == (longlong *)0x0) {
code_r0x000141898b88:
    (**(code **)(*(longlong *)param_1[0x4c] + 0x280))((longlong *)param_1[0x4c],1);
    (**(code **)(*(longlong *)param_1[0x4e] + 0x280))((longlong *)param_1[0x4e],1);
    (**(code **)(*(longlong *)param_1[0x4f] + 0x280))((longlong *)param_1[0x4f],1);
    return;
  }
  iVar12 = *(int *)((longlong)param_2 + 0xc);
  if (iVar12 < iRam00000001461958d4) {
    uVar14 = iVar12 >> 0x1f & 0xffff;
    uVar5 = iVar12 + uVar14;
    lVar7 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
            (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
  }
  else {
    lVar7 = 0;
  }
  if ((*(uint *)(lVar7 + 8) >> 0x1d & 1) != 0) goto code_r0x000141898b88;
  pplVar18 = (longlong **)(param_1 + 0x4c);
  plVar16 = param_1 + 0x4e;
  ppuVar17 = (undefined **)(param_1 + 0x4f);
  (**(code **)(**pplVar18 + 0x280))(*pplVar18,4);
  (**(code **)(*(longlong *)*plVar16 + 0x280))((longlong *)*plVar16,4);
  (**(code **)(*(longlong *)*ppuVar17 + 0x280))(*ppuVar17,4);
  cVar3 = '\x01';
  uVar6 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar7 = func_0x000143a637b0(uVar6,0);
  if (lVar7 != 0) {
    lVar8 = FUN_141b6f910();
    if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) + (longlong)*(int *)(lVar8 + 0x38) * 8)
        == lVar8 + 0x30)) {
      cVar3 = func_0x0001415c8f40();
    }
  }
  plVar1 = (longlong *)param_1[0x51];
  if (plVar1 == (longlong *)0x0) {
code_r0x0001418980c1:
    if (cVar3 != '\0') {
code_r0x0001418980ca:
      lVar7 = param_1[0x51];
      if (lVar7 != 0) {
        iVar12 = *(int *)(lVar7 + 0xc);
        if (iVar12 < iRam00000001461958d4) {
          uVar14 = iVar12 >> 0x1f & 0xffff;
          uVar5 = iVar12 + uVar14;
          lVar8 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                  (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
        }
        else {
          lVar8 = 0;
        }
        if (((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) && (0 < (int)param_2[0xc4])) {
          FUN_1418d0070(lVar7,*(undefined8 *)param_2[0xc3]);
        }
      }
      lVar7 = param_1[0x52];
      if (lVar7 != 0) {
        iVar12 = *(int *)(lVar7 + 0xc);
        if (iVar12 < iRam00000001461958d4) {
          uVar14 = iVar12 >> 0x1f & 0xffff;
          uVar5 = iVar12 + uVar14;
          lVar8 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                  (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
        }
        else {
          lVar8 = 0;
        }
        if (((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) && (1 < (int)param_2[0xc4])) {
          FUN_1418d0070(lVar7,*(undefined8 *)(param_2[0xc3] + 8));
        }
      }
    }
  }
  else {
    iVar12 = *(int *)((longlong)plVar1 + 0xc);
    if (iVar12 < iRam00000001461958d4) {
      uVar14 = iVar12 >> 0x1f & 0xffff;
      uVar5 = iVar12 + uVar14;
      lVar7 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
              (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
    }
    else {
      lVar7 = 0;
    }
    if (((*(uint *)(lVar7 + 8) >> 0x1d & 1) != 0) || (param_1[0x52] == 0))
    goto code_r0x0001418980c1;
    iVar12 = *(int *)(param_1[0x52] + 0xc);
    if (iVar12 < iRam00000001461958d4) {
      uVar14 = iVar12 >> 0x1f & 0xffff;
      uVar5 = iVar12 + uVar14;
      lVar7 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
              (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
    }
    else {
      lVar7 = 0;
    }
    if ((*(uint *)(lVar7 + 8) >> 0x1d & 1) != 0) goto code_r0x0001418980c1;
    if (cVar3 != '\0') {
      (**(code **)(*plVar1 + 0x280))(plVar1,4);
      (**(code **)(*(longlong *)param_1[0x52] + 0x280))((longlong *)param_1[0x52],4);
      goto code_r0x0001418980ca;
    }
    (**(code **)(*plVar1 + 0x280))(plVar1,1);
    (**(code **)(*(longlong *)param_1[0x52] + 0x280))((longlong *)param_1[0x52],1);
  }
  pplStackX_10 = (longlong **)((ulonglong)pplStackX_10 & 0xffffffffffffff00);
  puStack_108 = &UNK_144b78ad0;
  pplStackX_18 = (longlong **)0x0;
  lStack_100 = 0;
  uStack_f8 = 0;
  uStack_f0 = 0;
  lStack_e8 = 0;
  uStack_e0 = 0;
  uStack_d8 = 0;
  uStack_78 = (longlong *)CONCAT44(uStack_78._4_4_,(undefined4)uStack_78);
  if (param_1[0x53] == 0) {
code_r0x0001418986f5:
    lVar7 = lStack_e8;
  }
  else {
    iVar12 = *(int *)(param_1[0x53] + 0xc);
    if (iVar12 < iRam00000001461958d4) {
      uVar14 = iVar12 >> 0x1f & 0xffff;
      uVar5 = iVar12 + uVar14;
      lVar7 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
              (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
    }
    else {
      lVar7 = 0;
    }
    uStack_78 = (longlong *)CONCAT44(uStack_78._4_4_,(undefined4)uStack_78);
    if ((*(uint *)(lVar7 + 8) >> 0x1d & 1) != 0) goto code_r0x0001418986f5;
    pplStackX_18 = pplVar18;
    lVar7 = func_0x0001414a7540();
    if (lVar7 == 0) {
code_r0x000141898b74:
      lVar7 = lStack_e8;
      goto code_r0x000141898b78;
    }
    iVar12 = *(int *)(lVar7 + 0xc);
    if (iVar12 < iRam00000001461958d4) {
      uVar14 = iVar12 >> 0x1f & 0xffff;
      uVar5 = iVar12 + uVar14;
      lVar8 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
              (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
    }
    else {
      lVar8 = 0;
    }
    if ((*(uint *)(lVar8 + 8) >> 0x1d & 1) != 0) goto code_r0x000141898b74;
    plStackX_20 = (longlong *)(lVar7 + 0x1a28);
    iStack_130 = 0;
    uStack_12c = 1;
    puStack_128 = (uint *)(lVar7 + 0x1a38);
    uStack_11c = 0;
    iStack_118 = 0;
    uVar5 = *(uint *)(lVar7 + 0x1a50);
    if (uVar5 != 0) {
      puVar20 = puStack_128;
      if (*(uint **)(lVar7 + 0x1a48) != (uint *)0x0) {
        puVar20 = *(uint **)(lVar7 + 0x1a48);
      }
      uVar14 = *puVar20;
      iStack_130 = 0;
      iStack_118 = 0;
      while (pplVar18 = pplStackX_18, uVar14 == 0) {
        lVar8 = (longlong)iStack_130;
        iVar12 = iStack_130 + 1;
        iStack_118 = iStack_118 + 0x20;
        bVar22 = (int)(((int)(uVar5 - 1) >> 0x1f & 0x1fU) + (uVar5 - 1)) >> 5 <= iStack_130;
        iStack_130 = iVar12;
        uStack_11c = uVar5;
        if (bVar22) goto code_r0x000141898358;
        uVar14 = puVar20[lVar8 + 1];
      }
      uStack_12c = uVar14 - 1 & uVar14 ^ uVar14;
      uVar13 = (ulonglong)uStack_12c * 2 | 1;
      lVar8 = 0x3f;
      if (uVar13 != 0) {
        for (; uVar13 >> lVar8 == 0; lVar8 = lVar8 + -1) {
        }
      }
      uStack_11c = iStack_118 + -1 + (int)lVar8;
      if ((int)uVar5 < (int)uStack_11c) {
        uStack_11c = uVar5;
      }
    }
code_r0x000141898358:
    uStack_120 = 0xffffffff;
    uStack_150 = CONCAT44(uStack_12c,iStack_130);
    uStack_140 = CONCAT44(uStack_11c,0xffffffff);
    uStack_138 = CONCAT44(uStack_114,iStack_118);
    iStack_70 = iStack_130;
    uStack_6c = uStack_12c;
    uVar14 = *(uint *)(lVar7 + 0x1a50);
    uVar21 = -1 << ((byte)uVar14 & 0x1f);
    uStack_148 = CONCAT44(uVar14,uVar21);
    uVar19 = uVar14 & 0xffffffe0;
    if (uVar14 != uVar5) {
      puVar20 = puStack_128;
      if (*(uint **)(lVar7 + 0x1a48) != (uint *)0x0) {
        puVar20 = *(uint **)(lVar7 + 0x1a48);
      }
      uVar21 = puVar20[(int)uVar14 >> 5] & uVar21;
      iVar12 = (int)uVar14 >> 5;
      while (uVar21 == 0) {
        uVar19 = uVar19 + 0x20;
        if ((int)((uVar5 - 1) + ((int)(uVar5 - 1) >> 0x1f & 0x1fU)) >> 5 <= iVar12) {
          uStack_148 = CONCAT44(uVar5,(undefined4)uStack_148);
          goto code_r0x000141898432;
        }
        uVar21 = puVar20[(longlong)iVar12 + 1];
        uStack_148 = 0xffffffff;
        iVar12 = iVar12 + 1;
      }
      uVar13 = (ulonglong)(uVar21 - 1 & uVar21 ^ uVar21) * 2 | 1;
      lVar7 = 0x3f;
      if (uVar13 != 0) {
        for (; uVar13 >> lVar7 == 0; lVar7 = lVar7 + -1) {
        }
      }
      uVar14 = (uVar19 - 1) + (int)lVar7;
      if ((int)uVar5 < (int)uVar14) {
        uVar14 = uVar5;
      }
      uStack_148 = CONCAT44(uVar14,(undefined4)uStack_148);
    }
code_r0x000141898432:
    uStack_80 = uStack_148 >> 0x20;
    plStack_158 = plStackX_20;
    puStack_68 = puStack_128;
    uStack_60 = uStack_140;
    uStack_58 = uStack_138;
    uStack_78 = plStackX_20;
    while( true ) {
      lVar7 = (longlong)uStack_60._4_4_;
      if (((uStack_60._4_4_ == (int)uStack_80) && (puStack_68 == puStack_128)) &&
         (uStack_78 == plStackX_20)) {
        bVar22 = false;
      }
      else {
        bVar22 = true;
      }
      if (!bVar22) {
        goto code_r0x0001418985fe;
      }
      lVar8 = *uStack_78;
      uStack_c8 = *(undefined8 *)(lVar8 + lVar7 * 0x48);
      ppuStack_88 = &puStack_c0;
      puStack_c0 = &UNK_144b78ad0;
      uStack_b8 = *(longlong *)(lVar8 + 0x10 + lVar7 * 0x48);
      iStack_b0 = *(int *)(lVar8 + 0x18 + lVar7 * 0x48);
      uStack_ac = *(undefined4 *)(lVar8 + 0x1c + lVar7 * 0x48);
      uStack_a8 = *(undefined4 *)(lVar8 + 0x20 + lVar7 * 0x48);
      plStack_158 = &lStack_a0;
      lStack_a0 = 0;
      iStack_98 = *(int *)(lVar8 + 0x30 + lVar7 * 0x48);
      pplStackX_18 = (longlong **)CONCAT44(pplStackX_18._4_4_,iStack_98);
      plStack_110 = *(longlong **)(lVar8 + 0x28 + lVar7 * 0x48);
      if (iStack_98 == 0) {
        uStack_94 = 0;
      }
      else {
        FUN_1408132f0(&lStack_a0,iStack_98,0);
        func_0x0001443f7454(lStack_a0,plStack_110);
      }
      uStack_90 = *(undefined4 *)(lVar8 + 0x38 + lVar7 * 0x48);
      uStack_8c = *(undefined4 *)(lVar8 + 0x3c + lVar7 * 0x48);
      pplStackX_18 = pplVar18;
      plStack_110 = plVar16;
      ppuStack_88 = ppuVar17;
      if ((((int)param_2[0x6a] == (int)uStack_b8) &&
          (*(int *)((longlong)param_2 + 0x354) == uStack_b8._4_4_)) &&
         ((int)param_2[0x6b] == iStack_b0)) break;
      if (lStack_a0 != 0) {
        FUN_141ca4720();
      }
      uStack_60 = CONCAT44(uStack_60._4_4_,(uint)uStack_60 & ~uStack_6c);
      FUN_14080a650();
    }
    lStack_100 = uStack_b8;
    uStack_f8 = CONCAT44(uStack_ac,iStack_b0);
    uStack_f0 = uStack_a8;
    FUN_140b8a880(&lStack_e8,&lStack_a0);
    uStack_d8 = CONCAT44(uStack_8c,uStack_90);
    if (lStack_a0 != 0) {
      FUN_141ca4720();
    }
    plVar16 = plStack_110;
    ppuVar17 = ppuStack_88;
    pplVar18 = pplStackX_18;
    if ((int)uStack_f8 == 5) {
      pplStackX_10 = (longlong **)CONCAT71(pplStackX_10._1_7_,1);
    }
code_r0x0001418985fe:
    if ((lStack_100 == 0) || ((int)uStack_f8 == 0)) {
      (**(code **)(*(longlong *)param_1[0x53] + 0x280))((longlong *)param_1[0x53],1);
      goto code_r0x0001418986f5;
    }
    (**(code **)(*(longlong *)param_1[0x53] + 0x280))((longlong *)param_1[0x53],4);
    pplStackX_18 = &plStack_158;
    plStack_158 = (longlong *)0x0;
    lVar8 = (longlong)(int)uStack_e0;
    uStack_150 = CONCAT44(uStack_150._4_4_,(int)uStack_e0);
    if ((int)uStack_e0 == 0) {
      uStack_150 = uStack_e0 & 0xffffffff;
      lVar7 = lStack_e8;
    }
    else {
      FUN_1408132f0(&plStack_158,uStack_e0 & 0xffffffff,0);
      lVar7 = lStack_e8;
      func_0x0001443f7454(plStack_158,lStack_e8,lVar8 * 2);
    }
    lVar8 = FUN_141a5cad0(&plStack_158);
    if (lVar8 != 0) {
      iVar12 = *(int *)(lVar8 + 0xc);
      if (iVar12 < iRam00000001461958d4) {
        uVar14 = iVar12 >> 0x1f & 0xffff;
        uVar5 = iVar12 + uVar14;
        lVar10 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                 (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
      }
      else {
        lVar10 = 0;
      }
      if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) == 0) {
        (**(code **)(*(longlong *)param_1[0x53] + 0x2e0))((longlong *)param_1[0x53],lVar8,0);
      }
    }
  }
  lVar8 = FUN_143159260(*pplVar18);
  if (lVar8 != 0) {
    puVar9 = (undefined8 *)FUN_14178f2c0(param_2,&pplStackX_18);
    lVar10 = FUN_141a54d80(param_1,(char)param_1[0x54],*puVar9);
    if (lVar10 != 0) {
      iVar12 = *(int *)(lVar10 + 0xc);
      if (iVar12 < iRam00000001461958d4) {
        uVar14 = iVar12 >> 0x1f & 0xffff;
        uVar5 = iVar12 + uVar14;
        lVar11 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                 (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
      }
      else {
        lVar11 = 0;
      }
      if ((*(uint *)(lVar11 + 8) >> 0x1d & 1) == 0) {
        puVar9 = (undefined8 *)FUN_141d7df70(&plStackX_20,&UNK_144bd3730,1);
        FUN_143732ae0(lVar8,*puVar9,lVar10);
        lVar10 = func_0x0001414a7540(param_1);
        if (lVar10 != 0) {
          FUN_1414ab2c0(lVar10,*(undefined4 *)((longlong)param_2 + 0x754));
        }
        puVar9 = (undefined8 *)FUN_141d7df70(&pplStackX_18,&UNK_144bd4d48,1);
        FUN_1437329b0(lVar8,*puVar9);
        puVar9 = (undefined8 *)FUN_141d7df70(&pplStackX_10,&UNK_144b7c274,1);
        FUN_1437329b0(lVar8,*puVar9);
      }
    }
  }
  uVar6 = (**(code **)(*param_2 + 0x690))(param_2,&plStack_158);
  uVar6 = FUN_141ca4b90(&iStack_130,uVar6);
  (**(code **)(*(longlong *)*plVar16 + 0x2d8))((longlong *)*plVar16,uVar6);
  if (plStack_158 != (longlong *)0x0) {
    FUN_141ca4720();
  }
  uVar6 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar8 = FUN_14361e4a0(uVar6,0);
  if (param_2[0x1c] == lVar8) {
    lVar8 = func_0x00014153d070(param_1);
    if (lVar8 != 0) {
      lVar8 = func_0x000140b1c200(lVar8);
      if (lVar8 != 0) {
        pplStackX_10 = &plStack_158;
        plStack_158 = (longlong *)0x0;
        iVar12 = *(int *)(lVar8 + 0x50);
        uVar6 = *(undefined8 *)(lVar8 + 0x48);
        uStack_150 = CONCAT44(uStack_150._4_4_,iVar12);
        if (iVar12 == 0) {
          uStack_150 = 0;
        }
        else {
          FUN_1408132f0(&plStack_158,iVar12,0);
          func_0x0001443f7454(plStack_158,uVar6,(longlong)iVar12 * 2);
        }
        uVar6 = FUN_141ca4b90(&iStack_130,&plStack_158);
        (**(code **)(*(longlong *)*plVar16 + 0x2d8))((longlong *)*plVar16,uVar6);
        if (plStack_158 != (longlong *)0x0) {
          FUN_141ca4720();
        }
      }
    }
  }
  puVar9 = (undefined8 *)func_0x00014178f2a0(param_2,&pplStackX_10);
  uVar6 = func_0x0001414dc730(param_1);
  uVar6 = FUN_141503820(uVar6,&iStack_130,*puVar9);
  (**(code **)(*(longlong *)*ppuVar17 + 0x2d8))(*ppuVar17,uVar6);
  lVar8 = FUN_14361e4a0(param_1,0);
  if (lVar8 != 0) {
    lVar10 = FUN_141adcbd0();
    if ((*(int *)(lVar10 + 0x38) <= *(int *)(*(longlong *)(lVar8 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar8 + 0x10) + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8)
        == lVar10 + 0x30)) {
      iVar12 = *(int *)(lVar8 + 0xc);
      if (iVar12 < iRam00000001461958d4) {
        uVar14 = iVar12 >> 0x1f & 0xffff;
        uVar5 = iVar12 + uVar14;
        lVar10 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                 (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
      }
      else {
        lVar10 = 0;
      }
      if (((*(uint *)(lVar10 + 8) >> 0x1d & 1) == 0) &&
         (plVar16 = *(longlong **)(lVar8 + 0x228), plVar16 != (longlong *)0x0)) {
        lVar11 = FUN_141aef960();
        lVar10 = plVar16[2];
        lVar8 = lVar11 + 0x30;
        if ((*(int *)(lVar11 + 0x38) <= *(int *)(lVar10 + 0x38)) &&
           (*(longlong *)(*(longlong *)(lVar10 + 0x30) + (longlong)*(int *)(lVar11 + 0x38) * 8) ==
            lVar8)) {
          iVar12 = *(int *)((longlong)plVar16 + 0xc);
          if (iVar12 < iRam00000001461958d4) {
            uVar14 = iVar12 >> 0x1f & 0xffff;
            uVar5 = iVar12 + uVar14;
            lVar10 = (longlong)((int)uVar5 >> 0x10);
            lVar8 = *(longlong *)(lRam00000001461958c0 + lVar10 * 8);
            lVar11 = lVar8 + (longlong)(int)((uVar5 & 0xffff) - uVar14) * 0x18;
          }
          else {
            lVar11 = 0;
          }
          if ((*(uint *)(lVar11 + 8) >> 0x1d & 1) == 0) {
            if (*(char *)((longlong)plVar16 + 0x42a) == '\x05') {
              bVar22 = *(char *)((longlong)param_2 + 0x42a) == '\x01';
            }
            else {
              bVar22 = *(char *)((longlong)plVar16 + 0x42a) == *(char *)((longlong)param_2 + 0x42a);
            }
            FUN_141b48660(param_1,CONCAT71((int7)((ulonglong)lVar10 >> 8),bVar22),
                          CONCAT71((int7)((ulonglong)lVar8 >> 8),plVar16 == param_2));
            cVar3 = FUN_141a65c80(param_1,7);
            if (cVar3 == '\0') {
              (**(code **)(*(longlong *)param_1[0x4d] + 0x280))((longlong *)param_1[0x4d],1);
            }
            else {
              uVar6 = func_0x0001414a7540(param_1);
              lVar8 = FUN_1414ab2c0(uVar6,(int)param_2[0xea]);
              plVar16 = (longlong *)param_1[0x4d];
              pcVar2 = *(code **)(*plVar16 + 0x280);
              uVar15 = (undefined7)((ulonglong)*plVar16 >> 8);
              if (lVar8 == 0) {
                (*pcVar2)(plVar16,CONCAT71(uVar15,1));
              }
              else {
                (*pcVar2)(plVar16,CONCAT71(uVar15,4));
                FUN_141a72610(param_1[0x4d],lVar8 + 0x30);
              }
            }
          }
        }
      }
    }
  }
  lVar8 = FUN_1414e04a0(param_1);
  if (*(char *)(lVar8 + 0x178) == '\x05') {
    lVar8 = func_0x000141445db0(param_1);
    if (*(char *)(lVar8 + 0x1f2) == '\0') {
      if ((*(byte *)((longlong)param_2 + 0x22a) & 8) == 0) {
        uVar6 = func_0x00014153d070(param_1);
        lVar8 = func_0x000140b1c200(uVar6);
        *(undefined4 *)((longlong)param_2 + 0x33c) = *(undefined4 *)(lVar8 + 0x168);
      }
      else {
        *(undefined4 *)((longlong)param_2 + 0x33c) = 0;
      }
    }
  }
  uVar4 = FUN_141a54f10(param_1,*(undefined4 *)((longlong)param_2 + 0x33c));
  FUN_141b486b0(param_1,uVar4);
code_r0x000141898b78:
  if (lVar7 == 0) {
    return;
  }
  FUN_141ca4720(lVar7);
  return;
}


