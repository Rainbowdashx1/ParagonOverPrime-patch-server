// Entry: 141489c00
// Requested addresses: 141489c00
// Status: ok

undefined8 FUN_141489c00(longlong param_1,longlong *param_2,undefined8 *param_3)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  uint uVar4;
  char cVar5;
  int iVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  undefined8 *puVar9;
  ulonglong uVar10;
  longlong lVar11;
  uint uVar12;
  uint uVar13;
  uint uVar14;
  uint *puVar15;
  uint *puVar16;
  bool bVar17;
  longlong *plStack_218;
  undefined8 uStack_210;
  longlong *plStack_208;
  undefined8 uStack_200;
  longlong lStack_1f8;
  undefined8 uStack_1f0;
  longlong lStack_1e8;
  undefined8 uStack_1e0;
  int iStack_1d8;
  uint uStack_1d4;
  uint *puStack_1d0;
  undefined4 uStack_1c8;
  uint uStack_1c4;
  int iStack_1c0;
  undefined4 uStack_1bc;
  longlong lStack_1b8;
  int iStack_1b0;
  undefined4 uStack_1ac;
  longlong lStack_1a8;
  longlong *plStack_1a0;
  longlong lStack_198;
  int iStack_190;
  undefined4 uStack_18c;
  longlong lStack_188;
  longlong *plStack_180;
  int iStack_178;
  uint uStack_174;
  uint *puStack_170;
  undefined4 uStack_168;
  uint uStack_164;
  int iStack_160;
  undefined4 uStack_15c;
  longlong *plStack_158;
  undefined8 uStack_150;
  uint *puStack_148;
  undefined8 uStack_140;
  undefined8 uStack_138;
  longlong *plStack_130;
  undefined8 uStack_128;
  undefined8 uStack_120;
  undefined8 uStack_118;
  undefined8 uStack_110;
  int iStack_108;
  int iStack_104;
  int iStack_100;
  undefined8 uStack_f8;
  int iStack_f0;
  uint uStack_ec;
  uint *puStack_e8;
  undefined8 uStack_e0;
  undefined8 uStack_d8;
  uint uStack_c0;
  uint uStack_bc;
  undefined1 auStack_b0 [16];
  undefined1 auStack_a0 [8];
  longlong *plStack_98;
  undefined1 auStack_88 [8];
  longlong *plStack_80;
  undefined1 auStack_70 [8];
  longlong *plStack_68;
  undefined1 auStack_58 [8];
  longlong *plStack_50;
  
  if ((int)param_2[1] < 2) {
    lVar11 = *param_2;
    goto LAB_14148a5c6;
  }
  uVar7 = FUN_140805450(auStack_b0);
  uVar8 = FUN_14153d080(param_1);
  cVar5 = FUN_14153f520(uVar8,uVar7);
  if (cVar5 == '\0') {
    if ((((*(int *)(param_1 + 0x1a0) - *(int *)(param_1 + 0x1cc)) - *(int *)(param_1 + 0x17c)) -
        *(int *)(param_1 + 0x8c)) + *(int *)(param_1 + 0x150) + *(int *)(param_1 + 0x60) <
        *(int *)(param_1 + 0x1f8)) {
      plStack_158 = (longlong *)(param_1 + 0x58);
      iStack_1d8 = 0;
      uStack_1d4 = 1;
      puStack_1d0 = (uint *)(param_1 + 0x68);
      uStack_1c4 = 0;
      iStack_1c0 = 0;
      uVar4 = *(uint *)(param_1 + 0x80);
      if (uVar4 != 0) {
        puVar15 = puStack_1d0;
        if (*(uint **)(param_1 + 0x78) != (uint *)0x0) {
          puVar15 = *(uint **)(param_1 + 0x78);
        }
        uVar12 = *puVar15;
        iStack_1d8 = 0;
        iStack_1c0 = 0;
        while (uVar12 == 0) {
          iStack_1d8 = iStack_1d8 + 1;
          iStack_1c0 = iStack_1c0 + 0x20;
          if ((int)(((int)(uVar4 - 1) >> 0x1f & 0x1fU) + (uVar4 - 1)) >> 5 < iStack_1d8)
          goto LAB_141489ef1;
          uVar12 = puVar15[iStack_1d8];
        }
        uStack_1d4 = uVar12 - 1 & uVar12 ^ uVar12;
        uVar10 = (ulonglong)uStack_1d4 * 2 | 1;
        lVar11 = 0x3f;
        if (uVar10 != 0) {
          for (; uVar10 >> lVar11 == 0; lVar11 = lVar11 + -1) {
          }
        }
        uStack_1c4 = (int)lVar11 + -1 + iStack_1c0;
        if ((int)uVar4 < (int)uStack_1c4) {
LAB_141489ef1:
          uStack_1c4 = uVar4;
        }
      }
      uStack_1c8 = 0xffffffff;
      uStack_150 = CONCAT44(uStack_1d4,iStack_1d8);
      uStack_140 = CONCAT44(uStack_1c4,0xffffffff);
      uStack_138 = CONCAT44(uStack_1bc,iStack_1c0);
      iStack_f0 = iStack_1d8;
      uStack_ec = uStack_1d4;
      uStack_bc = *(uint *)(param_1 + 0x80);
      iVar6 = (int)uStack_bc >> 5;
      uStack_c0 = -1 << ((byte)uStack_bc & 0x1f);
      uVar13 = uStack_bc & 0xffffffe0;
      puStack_148 = puStack_1d0;
      puStack_e8 = puStack_1d0;
      uStack_e0 = uStack_140;
      uStack_d8 = uStack_138;
      uStack_f8 = plStack_158;
      uVar12 = uStack_bc;
      if (uStack_bc != uVar4) {
        puVar15 = puStack_1d0;
        if (*(uint **)(param_1 + 0x78) != (uint *)0x0) {
          puVar15 = *(uint **)(param_1 + 0x78);
        }
        uVar12 = puVar15[iVar6] & uStack_c0;
        while (uVar12 == 0) {
          iVar6 = iVar6 + 1;
          uVar13 = uVar13 + 0x20;
          if ((int)(((int)(uVar4 - 1) >> 0x1f & 0x1fU) + (uVar4 - 1)) >> 5 < iVar6)
          goto LAB_141489fc3;
          uVar12 = puVar15[iVar6];
          uStack_c0 = 0xffffffff;
        }
        uVar10 = (ulonglong)(uVar12 - 1 & uVar12 ^ uVar12) * 2 | 1;
        lVar11 = 0x3f;
        if (uVar10 != 0) {
          for (; uVar10 >> lVar11 == 0; lVar11 = lVar11 + -1) {
          }
        }
        iStack_108 = (int)lVar11;
        uStack_bc = iStack_108 + -1 + uVar13;
        if ((int)uVar4 < (int)uStack_bc) {
LAB_141489fc3:
          uStack_bc = uVar4;
        }
        uVar12 = uStack_bc;
      }
      while( true ) {
        if (((uStack_e0._4_4_ == uVar12) && (puStack_e8 == puStack_1d0)) &&
           (uStack_f8 == (longlong *)(param_1 + 0x58))) {
          bVar17 = false;
        }
        else {
          bVar17 = true;
        }
        if (!bVar17) {
          plStack_218 = (longlong *)(param_1 + 0x148);
          iStack_178 = 0;
          uStack_174 = 1;
          puVar15 = (uint *)(param_1 + 0x158);
          uStack_164 = 0;
          iStack_160 = 0;
          uVar4 = *(uint *)(param_1 + 0x170);
          if (uVar4 == 0) goto LAB_14148a2bd;
          puVar16 = puVar15;
          if (*(uint **)(param_1 + 0x168) != (uint *)0x0) {
            puVar16 = *(uint **)(param_1 + 0x168);
          }
          uVar12 = *puVar16;
          iStack_178 = 0;
          iStack_160 = 0;
          goto joined_r0x00014148a266;
        }
        puVar9 = (undefined8 *)(*uStack_f8 + (longlong)(int)uStack_e0._4_4_ * 0x28);
        plStack_218 = &lStack_1b8;
        lStack_1b8 = 0;
        iStack_1b0 = *(int *)(puVar9 + 1);
        uVar7 = *puVar9;
        if (iStack_1b0 == 0) {
          uStack_1ac = 0;
        }
        else {
          FUN_1408132f0(&lStack_1b8,iStack_1b0,0);
          func_0x0001443f7454(lStack_1b8,uVar7);
        }
        lStack_1a8 = puVar9[2];
        plStack_1a0 = (longlong *)puVar9[3];
        if (plStack_1a0 != (longlong *)0x0) {
          *(int *)(plStack_1a0 + 1) = (int)plStack_1a0[1] + 1;
        }
        iVar6 = *(int *)(lStack_1a8 + 0x20);
        if (iVar6 == (int)param_2[1]) {
          if (iVar6 < 2) {
            bVar17 = true;
          }
          else {
            iVar6 = func_0x000141c73aa0(*(undefined8 *)(lStack_1a8 + 0x18),*param_2);
            bVar17 = iVar6 == 0;
          }
        }
        else {
          bVar17 = iVar6 + (int)param_2[1] == 1;
        }
        plVar1 = plStack_1a0;
        if (bVar17) break;
        if (plStack_1a0 != (longlong *)0x0) {
          plVar3 = plStack_1a0 + 1;
          *(int *)plVar3 = (int)*plVar3 + -1;
          if ((int)*plVar3 == 0) {
            (**(code **)*plStack_1a0)(plStack_1a0);
            piVar2 = (int *)((longlong)plVar1 + 0xc);
            *piVar2 = *piVar2 + -1;
            if (*piVar2 == 0) {
              (**(code **)(*plVar1 + 8))(plVar1,1);
            }
          }
        }
        if (lStack_1b8 != 0) {
          FUN_141ca4720();
        }
        uStack_e0 = CONCAT44(uStack_e0._4_4_,(uint)uStack_e0 & ~uStack_ec);
        FUN_14080a650(&iStack_f0);
      }
      plStack_218 = &lStack_1f8;
      lStack_1f8 = 0;
      uStack_1f0 = 0;
      FUN_140813ba0(&lStack_1f8,0x33);
      iVar6 = (int)uStack_1f0 + 0x33;
      uStack_1f0 = CONCAT44(uStack_1f0._4_4_,iVar6);
      if (uStack_1f0._4_4_ < iVar6) {
        FUN_1408136b0(&lStack_1f8);
      }
      FUN_141c6cfd0(lStack_1f8,&UNK_144b7c030,0x66);
      puVar9 = (undefined8 *)FUN_141a5c230(auStack_70,&lStack_1f8);
      uVar7 = *param_3;
      *param_3 = *puVar9;
      *puVar9 = uVar7;
      uVar7 = param_3[1];
      param_3[1] = puVar9[1];
      puVar9[1] = uVar7;
      *(undefined4 *)(param_3 + 2) = *(undefined4 *)(puVar9 + 2);
      if (plStack_68 != (longlong *)0x0) {
        LOCK();
        plVar1 = plStack_68 + 1;
        lVar11 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar11 == 1) {
          (**(code **)*plStack_68)(plStack_68);
          LOCK();
          piVar2 = (int *)((longlong)plStack_68 + 0xc);
          iVar6 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plStack_68 + 8))(plStack_68,1);
          }
        }
      }
      plVar1 = plStack_1a0;
      if (plStack_1a0 != (longlong *)0x0) {
        plVar3 = plStack_1a0 + 1;
        *(int *)plVar3 = (int)*plVar3 + -1;
        if ((int)*plVar3 == 0) {
          (**(code **)*plStack_1a0)(plStack_1a0);
          piVar2 = (int *)((longlong)plVar1 + 0xc);
          *piVar2 = *piVar2 + -1;
          if (*piVar2 == 0) {
            (**(code **)(*plVar1 + 8))(plVar1,1);
          }
        }
      }
      if (lStack_1b8 != 0) {
        FUN_141ca4720();
      }
    }
    else {
      plStack_218 = (longlong *)0x0;
      uStack_210 = 0;
      FUN_140813ba0(&plStack_218,0x35);
      iVar6 = (int)uStack_210 + 0x35;
      uStack_210 = CONCAT44(uStack_210._4_4_,iVar6);
      if (uStack_210._4_4_ < iVar6) {
        FUN_1408136b0(&plStack_218);
      }
      FUN_141c6cfd0(plStack_218,&UNK_144b7bfc0,0x6a);
      puVar9 = (undefined8 *)FUN_141a5c230(auStack_88,&plStack_218);
      uVar7 = *param_3;
      *param_3 = *puVar9;
      *puVar9 = uVar7;
      uVar7 = param_3[1];
      param_3[1] = puVar9[1];
      puVar9[1] = uVar7;
      *(undefined4 *)(param_3 + 2) = *(undefined4 *)(puVar9 + 2);
      if (plStack_80 != (longlong *)0x0) {
        LOCK();
        plVar1 = plStack_80 + 1;
        lVar11 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar11 == 1) {
          (**(code **)*plStack_80)(plStack_80);
          LOCK();
          piVar2 = (int *)((longlong)plStack_80 + 0xc);
          iVar6 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plStack_80 + 8))(plStack_80,1);
          }
        }
      }
    }
  }
  else {
    plStack_208 = (longlong *)0x0;
    uStack_200 = 0;
    FUN_140813ba0(&plStack_208,0x2e);
    iVar6 = (int)uStack_200 + 0x2e;
    uStack_200 = CONCAT44(uStack_200._4_4_,iVar6);
    if (uStack_200._4_4_ < iVar6) {
      FUN_1408136b0(&plStack_208);
    }
    FUN_141c6cfd0(plStack_208,&UNK_144b7bf60,0x5c);
    puVar9 = (undefined8 *)FUN_141a5c230(auStack_a0,&plStack_208);
    uVar7 = *param_3;
    *param_3 = *puVar9;
    *puVar9 = uVar7;
    uVar7 = param_3[1];
    param_3[1] = puVar9[1];
    puVar9[1] = uVar7;
    *(undefined4 *)(param_3 + 2) = *(undefined4 *)(puVar9 + 2);
    if (plStack_98 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_98 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*plStack_98)(plStack_98);
        LOCK();
        piVar2 = (int *)((longlong)plStack_98 + 0xc);
        iVar6 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar6 == 1) {
          (**(code **)(*plStack_98 + 8))(plStack_98,1);
        }
      }
    }
  }
  goto LAB_14148a5c3;
joined_r0x00014148a266:
  if (uVar12 != 0) goto LAB_14148a294;
  iStack_178 = iStack_178 + 1;
  iStack_160 = iStack_160 + 0x20;
  if ((int)(((int)(uVar4 - 1) >> 0x1f & 0x1fU) + (uVar4 - 1)) >> 5 < iStack_178) goto LAB_14148a2b9;
  uVar12 = puVar16[iStack_178];
  goto joined_r0x00014148a266;
LAB_14148a294:
  uStack_174 = uVar12 - 1 & uVar12 ^ uVar12;
  uVar10 = (ulonglong)uStack_174 * 2 | 1;
  lVar11 = 0x3f;
  if (uVar10 != 0) {
    for (; uVar10 >> lVar11 == 0; lVar11 = lVar11 + -1) {
    }
  }
  iStack_104 = (int)lVar11;
  uStack_164 = iStack_104 + -1 + iStack_160;
  if ((int)uVar4 < (int)uStack_164) {
LAB_14148a2b9:
    uStack_164 = uVar4;
  }
LAB_14148a2bd:
  uStack_168 = 0xffffffff;
  uStack_128 = CONCAT44(uStack_174,iStack_178);
  uStack_140 = CONCAT44(uStack_164,0xffffffff);
  uStack_138 = CONCAT44(uStack_15c,iStack_160);
  uStack_150 = CONCAT44(uStack_174,iStack_178);
  uVar12 = *(uint *)(param_1 + 0x170);
  iVar6 = (int)uVar12 >> 5;
  uVar13 = -1 << ((byte)uVar12 & 0x1f);
  uStack_120 = CONCAT44(uVar12,uVar13);
  uVar14 = uVar12 & 0xffffffe0;
  puStack_170 = puVar15;
  plStack_158 = plStack_218;
  puStack_148 = puVar15;
  plStack_130 = plStack_218;
  uStack_118 = uStack_140;
  uStack_110 = uStack_138;
  uVar7 = uStack_120;
  if (uVar12 != uVar4) {
    puVar16 = puVar15;
    if (*(uint **)(param_1 + 0x168) != (uint *)0x0) {
      puVar16 = *(uint **)(param_1 + 0x168);
    }
    uVar13 = puVar16[iVar6] & uVar13;
    while (uVar13 == 0) {
      iVar6 = iVar6 + 1;
      uVar14 = uVar14 + 0x20;
      if ((int)(((int)(uVar4 - 1) >> 0x1f & 0x1fU) + (uVar4 - 1)) >> 5 < iVar6) goto LAB_14148a383;
      uVar13 = puVar16[iVar6];
      uStack_120 = 0xffffffff;
    }
    uVar10 = (ulonglong)(uVar13 - 1 & uVar13 ^ uVar13) * 2 | 1;
    lVar11 = 0x3f;
    if (uVar10 != 0) {
      for (; uVar10 >> lVar11 == 0; lVar11 = lVar11 + -1) {
      }
    }
    iStack_100 = (int)lVar11;
    iVar6 = iStack_100 + -1 + uVar14;
    uStack_120 = CONCAT44(iVar6,(undefined4)uStack_120);
    uVar7 = uStack_120;
    if ((int)uVar4 < iVar6) {
LAB_14148a383:
      uStack_120 = CONCAT44(uVar4,(undefined4)uStack_120);
      uVar7 = uStack_120;
    }
  }
  while( true ) {
    if (((uStack_140._4_4_ == (int)((ulonglong)uVar7 >> 0x20)) && (puStack_148 == puVar15)) &&
       (plStack_158 == plStack_218)) {
      bVar17 = false;
    }
    else {
      bVar17 = true;
    }
    if (!bVar17) {
      if (*param_2 != 0) {
        FUN_141ca4720();
      }
      return 1;
    }
    puVar9 = (undefined8 *)(*plStack_158 + (longlong)uStack_140._4_4_ * 0x28);
    plStack_208 = &lStack_198;
    lStack_198 = 0;
    iStack_190 = *(int *)(puVar9 + 1);
    uVar8 = *puVar9;
    if (iStack_190 == 0) {
      uStack_18c = 0;
    }
    else {
      FUN_1408132f0(&lStack_198,iStack_190,0);
      func_0x0001443f7454(lStack_198,uVar8);
    }
    lStack_188 = puVar9[2];
    plStack_180 = (longlong *)puVar9[3];
    if (plStack_180 != (longlong *)0x0) {
      *(int *)(plStack_180 + 1) = (int)plStack_180[1] + 1;
    }
    iVar6 = *(int *)(lStack_188 + 0x20);
    if (iVar6 == (int)param_2[1]) {
      if (iVar6 < 2) {
        bVar17 = true;
      }
      else {
        iVar6 = func_0x000141c73aa0(*(undefined8 *)(lStack_188 + 0x18),*param_2);
        bVar17 = iVar6 == 0;
      }
    }
    else {
      bVar17 = iVar6 + (int)param_2[1] == 1;
    }
    plVar1 = plStack_180;
    if (bVar17) break;
    if (plStack_180 != (longlong *)0x0) {
      plVar3 = plStack_180 + 1;
      *(int *)plVar3 = (int)*plVar3 + -1;
      if ((int)*plVar3 == 0) {
        (**(code **)*plStack_180)(plStack_180);
        piVar2 = (int *)((longlong)plVar1 + 0xc);
        *piVar2 = *piVar2 + -1;
        if (*piVar2 == 0) {
          (**(code **)(*plVar1 + 8))(plVar1,1);
        }
      }
    }
    if (lStack_198 != 0) {
      FUN_141ca4720();
    }
    uStack_140 = CONCAT44(uStack_140._4_4_,(uint)uStack_140 & ~uStack_150._4_4_);
    FUN_14080a650(&uStack_150);
  }
  plStack_208 = &lStack_1e8;
  lStack_1e8 = 0;
  uStack_1e0 = 0;
  FUN_140813ba0(&lStack_1e8,0x34);
  iVar6 = (int)uStack_1e0 + 0x34;
  uStack_1e0 = CONCAT44(uStack_1e0._4_4_,iVar6);
  if (uStack_1e0._4_4_ < iVar6) {
    FUN_1408136b0(&lStack_1e8);
  }
  FUN_141c6cfd0(lStack_1e8,&UNK_144b7c0a0,0x68);
  puVar9 = (undefined8 *)FUN_141a5c230(auStack_58,&lStack_1e8);
  uVar7 = *param_3;
  *param_3 = *puVar9;
  *puVar9 = uVar7;
  uVar7 = param_3[1];
  param_3[1] = puVar9[1];
  puVar9[1] = uVar7;
  *(undefined4 *)(param_3 + 2) = *(undefined4 *)(puVar9 + 2);
  if (plStack_50 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_50 + 1;
    lVar11 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar11 == 1) {
      (**(code **)*plStack_50)(plStack_50);
      LOCK();
      piVar2 = (int *)((longlong)plStack_50 + 0xc);
      iVar6 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plStack_50 + 8))(plStack_50,1);
      }
    }
  }
  plVar1 = plStack_180;
  if (plStack_180 != (longlong *)0x0) {
    plVar3 = plStack_180 + 1;
    *(int *)plVar3 = (int)*plVar3 + -1;
    if ((int)*plVar3 == 0) {
      (**(code **)*plStack_180)(plStack_180);
      piVar2 = (int *)((longlong)plVar1 + 0xc);
      *piVar2 = *piVar2 + -1;
      if (*piVar2 == 0) {
        (**(code **)(*plVar1 + 8))(plVar1,1);
      }
    }
  }
  if (lStack_198 != 0) {
    FUN_141ca4720();
  }
LAB_14148a5c3:
  lVar11 = *param_2;
LAB_14148a5c6:
  if (lVar11 != 0) {
    FUN_141ca4720();
  }
  return 0;
}


