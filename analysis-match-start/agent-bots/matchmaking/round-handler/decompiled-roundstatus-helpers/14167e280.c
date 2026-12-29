// Function: FUN_14167e280
// Entry: 14167e280
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14167e280(longlong param_1)

{
  int *piVar1;
  undefined1 uVar2;
  undefined8 **ppuVar3;
  ulonglong uVar4;
  char cVar5;
  longlong lVar6;
  undefined8 uVar7;
  undefined8 *puVar8;
  undefined8 ***pppuVar9;
  longlong lVar10;
  longlong *plVar11;
  undefined1 *puVar12;
  longlong *plVar13;
  uint uVar14;
  undefined *puVar15;
  uint uVar16;
  undefined8 **ppuVar17;
  int iVar18;
  int iVar19;
  int iVar20;
  undefined1 auStack_278 [32];
  undefined1 uStack_258;
  undefined4 uStack_250;
  uint uStack_248;
  undefined1 auStack_244 [4];
  undefined8 **ppuStack_240;
  undefined8 uStack_238;
  undefined8 *puStack_230;
  ulonglong uStack_228;
  undefined8 *puStack_220;
  undefined8 uStack_218;
  undefined8 *puStack_210;
  undefined8 uStack_208;
  undefined4 uStack_200;
  undefined1 uStack_1fc;
  longlong lStack_1f8;
  ulonglong uStack_1f0;
  longlong lStack_1e8;
  undefined8 uStack_1e0;
  longlong lStack_1d8;
  undefined8 uStack_1d0;
  undefined4 uStack_1c8;
  undefined1 uStack_1c4;
  undefined8 uStack_1c0;
  undefined8 **ppuStack_1b8;
  int iStack_1b0;
  undefined4 uStack_1ac;
  undefined8 ***pppuStack_1a8;
  longlong *plStack_1a0;
  undefined8 uStack_198;
  undefined8 uStack_190;
  int iStack_188;
  undefined4 uStack_184;
  longlong *plStack_180;
  undefined4 uStack_178;
  longlong alStack_170 [2];
  longlong alStack_160 [2];
  undefined1 auStack_150 [8];
  longlong *plStack_148;
  undefined *apuStack_138 [2];
  undefined8 uStack_128;
  undefined *puStack_118;
  longlong lStack_110;
  longlong lStack_f8;
  ulonglong uStack_f0;
  undefined1 auStack_e8 [16];
  longlong lStack_d8;
  undefined4 uStack_d0;
  uint uStack_cc;
  undefined4 uStack_c8;
  int iStack_c4;
  undefined1 auStack_c0 [8];
  undefined1 *puStack_b8;
  int iStack_b0;
  undefined8 *puStack_a8;
  int iStack_a0;
  undefined1 auStack_98 [8];
  undefined8 uStack_90;
  longlong lStack_88;
  longlong *plStack_78;
  longlong alStack_68 [4];
  ulonglong uStack_48;
  
  uStack_48 = _DAT_146061e68 ^ (ulonglong)auStack_278;
  uStack_248 = 0;
  lVar6 = FUN_141a5bcd0();
  auStack_244[0] = *(undefined1 *)(param_1 + 0x1f8);
  FUN_140be68a0(*(longlong *)(*(longlong *)(param_1 + 0x118) + 0x270) + 0x140,auStack_244);
  FUN_141708910(*(undefined8 *)(*(longlong *)(param_1 + 0x118) + 0x288),
                *(undefined1 *)(param_1 + 0x1f8));
  if (*(char *)(lVar6 + 0x40140) == '\x02') {
    if ((*(char *)(*(longlong *)(param_1 + 0x118) + 0x3c1) != '\0') &&
       (cVar5 = *(char *)(param_1 + 0x1f8), cVar5 != 'd')) {
      uVar7 = FUN_1414df2a0(param_1);
      FUN_1414fb1b0(uVar7,cVar5);
    }
    if (*(char *)(param_1 + 0x1f8) == 'd') {
      puVar8 = (undefined8 *)FUN_141d7df70(&uStack_1c0,&UNK_144baf410,1);
      uVar7 = FUN_1415349d0(param_1);
      FUN_1415253e0(uVar7,*puVar8);
    }
  }
  else {
    uVar7 = FUN_1414df2a0(param_1);
    FUN_1414fb1b0(uVar7,*(undefined1 *)(param_1 + 0x1f8));
  }
  uVar7 = FUN_1414454e0(param_1);
  FUN_1414464b0(uVar7,alStack_170);
  uVar7 = FUN_141e33fd0();
  lVar6 = FUN_141f7d980(uVar7,0xffffffffffffffff,&UNK_144baf430);
  if (lVar6 == 0) {
    ppuStack_240 = (undefined8 **)0x0;
    uStack_238 = 0;
    FUN_140813ba0(&ppuStack_240,5);
    iVar19 = (int)uStack_238 + 5;
    uStack_238 = CONCAT44(uStack_238._4_4_,iVar19);
    if (uStack_238._4_4_ < iVar19) {
      FUN_1408136b0(&ppuStack_240);
    }
    ppuVar17 = ppuStack_240;
    FUN_141c6cfd0(ppuStack_240,&UNK_1446100b8,10);
    pppuVar9 = &ppuStack_240;
    uVar16 = 4;
  }
  else {
    uVar2 = *(undefined1 *)(param_1 + 0x1f8);
    uVar7 = FUN_141a9c690();
    FUN_141e2ffb0(uVar7,auStack_150,uVar2);
    uStack_248 = 9;
    puVar8 = (undefined8 *)FUN_141cc0d30(auStack_150);
    pppuStack_1a8 = &ppuStack_1b8;
    ppuStack_1b8 = (undefined8 **)0x0;
    iVar19 = *(int *)(puVar8 + 1);
    uVar7 = *puVar8;
    iStack_1b0 = iVar19;
    if (iVar19 == 0) {
      uStack_1ac = 0;
    }
    else {
      FUN_1408132f0(&ppuStack_1b8,iVar19,0);
      func_0x0001443f7454(ppuStack_1b8,uVar7,(longlong)iVar19 * 2);
    }
    pppuVar9 = &ppuStack_1b8;
    uVar16 = 0xb;
    ppuVar17 = ppuStack_240;
  }
  pppuStack_1a8 = (undefined8 ***)&uStack_190;
  uStack_190 = (undefined *)0x0;
  iStack_188 = *(int *)(pppuVar9 + 1);
  lVar6 = (longlong)iStack_188;
  ppuVar3 = *pppuVar9;
  uStack_248 = uVar16;
  if (iStack_188 == 0) {
    uStack_184 = 0;
  }
  else {
    FUN_1408132f0(&uStack_190,iStack_188,0);
    func_0x0001443f7454(uStack_190,ppuVar3,lVar6 * 2);
  }
  if ((uVar16 & 4) != 0) {
    uVar16 = uVar16 & 0xfffffffb;
    uStack_248 = uVar16;
    if (ppuVar17 != (undefined8 **)0x0) {
      FUN_141ca4720(ppuVar17);
    }
  }
  if ((uVar16 & 2) != 0) {
    uVar16 = uVar16 & 0xfffffffd;
    uStack_248 = uVar16;
    if (ppuStack_1b8 != (undefined8 **)0x0) {
      FUN_141ca4720();
    }
  }
  if ((uVar16 & 1) != 0) {
    uStack_248 = uVar16 & 0xfffffffe;
    uVar16 = uStack_248;
    if (plStack_148 != (longlong *)0x0) {
      LOCK();
      plVar11 = plStack_148 + 1;
      lVar6 = *plVar11;
      *(int *)plVar11 = (int)*plVar11 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_148)(plStack_148);
        LOCK();
        piVar1 = (int *)((longlong)plStack_148 + 0xc);
        iVar19 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar19 == 1) {
          (**(code **)(*plStack_148 + 8))(plStack_148,1);
        }
      }
      uVar16 = uStack_248;
    }
  }
  if (uStack_190 != (undefined *)0x0) {
    FUN_141ca4720();
  }
  if (alStack_170[0] != 0) {
    FUN_141ca4720();
  }
  if (*(char *)(param_1 + 0x1f8) != 'Z') goto code_r0x00014167e94f;
  lVar6 = *(longlong *)(param_1 + 0xa8);
  if (lVar6 == 0) {
    lVar6 = FUN_1434d1aa0(param_1);
  }
  lVar6 = FUN_1415c9740(lVar6);
  if ((lVar6 == 0) || (*(char *)(lVar6 + 0xc0) != '\x01')) {
    FUN_141687760(param_1,0,0);
    if (lVar6 != 0) goto code_r0x00014167e822;
code_r0x00014167e82e:
    func_0x000141a76310();
  }
  else {
    uStack_190 = &UNK_14167c7d0;
    iStack_188 = 0;
    lVar10 = *(longlong *)(param_1 + 0xa8);
    if (lVar10 == 0) {
      lVar10 = FUN_1434d1aa0(param_1);
    }
    if (*(longlong *)(lVar10 + 0x180) == 0) {
      uVar7 = *(undefined8 *)(lVar10 + 0x368);
    }
    else {
      uVar7 = *(undefined8 *)(*(longlong *)(lVar10 + 0x180) + 0xd0);
    }
    iVar19 = *(int *)(lVar6 + 0xc4);
    plStack_180 = (longlong *)0x0;
    uStack_178 = 0;
    uStack_248 = uVar16 | 0x10;
    plVar11 = (longlong *)FUN_141cb53c0(0,0x30);
    iVar20 = 3;
    uStack_178 = 3;
    plStack_180 = plVar11;
    if (plVar11 != (longlong *)0x0) {
      *plVar11 = (longlong)&UNK_1444f7988;
      lVar10 = func_0x000141c467c0();
      plVar11[2] = lVar10;
      *plVar11 = (longlong)&UNK_144519d68;
      FUN_141f88ac0(plVar11 + 3,param_1);
      *(undefined4 *)(plVar11 + 4) = (undefined4)uStack_190;
      *(undefined4 *)((longlong)plVar11 + 0x24) = uStack_190._4_4_;
      *(int *)(plVar11 + 5) = iStack_188;
      *(undefined4 *)((longlong)plVar11 + 0x2c) = uStack_184;
    }
    ppuStack_1b8 = &puStack_a8;
    puStack_a8 = (undefined8 *)0x0;
    iStack_a0 = 0;
    if (plVar11 != (longlong *)0x0) {
      (**(code **)(*plVar11 + 0x40))(plVar11,&puStack_a8);
    }
    FUN_141f88ac0(auStack_98,0);
    uStack_90 = 0;
    lStack_88 = 0;
    plStack_78 = (longlong *)0x0;
    uStack_250 = 0xbf800000;
    uStack_258 = 0;
    FUN_1439f21d0(uVar7,param_1 + 0x100,&puStack_a8,(float)iVar19);
    if (lStack_88 != 0) {
      plVar13 = alStack_68;
      if (plStack_78 != (longlong *)0x0) {
        plVar13 = plStack_78;
      }
      (**(code **)(*plVar13 + 0x10))();
    }
    if ((iStack_a0 != 0) && (puStack_a8 != (undefined8 *)0x0)) {
      (**(code **)*puStack_a8)(puStack_a8,0);
      if (puStack_a8 != (undefined8 *)0x0) {
        puStack_a8 = (undefined8 *)FUN_141cb53c0(puStack_a8,0,0);
      }
      iStack_a0 = 0;
    }
    if ((iStack_a0 != 0) && (puStack_a8 != (undefined8 *)0x0)) {
      (**(code **)*puStack_a8)(puStack_a8,0);
      if (puStack_a8 != (undefined8 *)0x0) {
        puStack_a8 = (undefined8 *)FUN_141cb53c0(puStack_a8,0,0);
      }
      iStack_a0 = 0;
    }
    if (puStack_a8 != (undefined8 *)0x0) {
      FUN_141ca4720();
    }
    puVar8 = (undefined8 *)0x0;
    if (plVar11 != (longlong *)0x0) {
      (**(code **)*plVar11)(plVar11,0);
      puVar8 = (undefined8 *)FUN_141cb53c0(plVar11,0,0);
      iVar20 = 0;
    }
    if ((iVar20 != 0) && (puVar8 != (undefined8 *)0x0)) {
      (**(code **)*puVar8)(puVar8,0);
      puVar8 = (undefined8 *)FUN_141cb53c0(puVar8,0,0);
    }
    if (puVar8 != (undefined8 *)0x0) {
      FUN_141ca4720(puVar8);
    }
    FUN_141687760(param_1,0,0);
code_r0x00014167e822:
    if (((*(byte *)(lVar6 + 0x34) & 0xf9) == 0) && (*(byte *)(lVar6 + 0x34) != 2))
    goto code_r0x00014167e82e;
  }
  if (*(char *)(param_1 + 0x1f8) == 'Z') {
    lVar6 = *(longlong *)(param_1 + 0xa8);
    if (lVar6 == 0) {
      lVar6 = FUN_1434d1aa0(param_1);
    }
    cVar5 = func_0x000143a679e0(lVar6);
    if ((cVar5 != '\0') && (*(char *)(param_1 + 0x108) == '\0')) {
      *(undefined1 *)(param_1 + 0x108) = 1;
      lVar6 = *(longlong *)(param_1 + 0xa8);
      if (lVar6 == 0) {
        lVar6 = FUN_1434d1aa0(param_1);
      }
      if (*(longlong *)(lVar6 + 0x120) != 0) {
        FUN_141ad0c00();
      }
      lVar6 = *(longlong *)(param_1 + 0x110);
      if (lVar6 != 0) {
        iVar19 = *(int *)(lVar6 + 0xc);
        if (iVar19 < iRam00000001461958d4) {
          uVar14 = iVar19 >> 0x1f & 0xffff;
          uVar16 = iVar19 + uVar14;
          lVar10 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar16 >> 0x10) * 8) +
                   (longlong)(int)((uVar16 & 0xffff) - uVar14) * 0x18;
        }
        else {
          lVar10 = 0;
        }
        if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) == 0) {
          uStack_128 = 0;
          puStack_118 = &UNK_144501cc0;
          apuStack_138[0] = &UNK_141667d70;
          lStack_110 = param_1;
          FUN_1416f0340(lVar6,*(float *)(*(longlong *)(param_1 + 0x118) + 0x348) - 2.0,apuStack_138)
          ;
        }
      }
    }
  }
code_r0x00014167e94f:
  if (*(char *)(param_1 + 0x1f8) == '2') {
    cVar5 = FUN_141a65c80(param_1,8);
    if ((cVar5 == '\0') && (cVar5 = FUN_141a65c80(param_1,9), cVar5 == '\0')) {
      plVar13 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
      plVar11 = plVar13 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
      for (; plVar13 != plVar11; plVar13 = plVar13 + 1) {
        lVar6 = *plVar13;
        if ((*(byte *)(lVar6 + 0x22a) & 8) != 0) {
          lVar10 = FUN_141aef960();
          if ((*(int *)(lVar10 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar10 + 0x38) * 8) == lVar10 + 0x30)) {
            puVar8 = (undefined8 *)func_0x00014178f2a0(lVar6,&ppuStack_240);
            FUN_1417aa070(lVar6,*puVar8,1,0);
            FUN_141676b60(param_1,lVar6,0);
          }
        }
      }
    }
    lVar6 = *(longlong *)(param_1 + 0xa8);
    if (lVar6 == 0) {
      lVar6 = FUN_1434d1aa0(param_1);
    }
    cVar5 = func_0x000143a679e0(lVar6);
    if (cVar5 != '\0') {
      lVar6 = *(longlong *)(param_1 + 0x118);
      cVar5 = *(char *)(lVar6 + 0x368);
      if ((cVar5 == '\x03') || (cVar5 == '\x04')) {
        lStack_1f8 = 0;
        uStack_1f0 = 0;
        lStack_1e8 = 0;
        uStack_1e0 = 0;
        lStack_1d8 = 0;
        uStack_1d0 = 0;
        uStack_1c8 = 1;
        uStack_1c4 = 0;
        plVar13 = *(longlong **)(lVar6 + 0x238);
        plVar11 = plVar13 + *(int *)(lVar6 + 0x240);
        for (; plVar13 != plVar11; plVar13 = plVar13 + 1) {
          lVar6 = *plVar13;
          if (lVar6 != 0) {
            lVar10 = FUN_141aef960();
            if (((*(int *)(lVar10 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
                (*(longlong *)
                  (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) +
                  (longlong)*(int *)(lVar10 + 0x38) * 8) == lVar10 + 0x30)) &&
               (cVar5 = func_0x000141a65970(*(undefined1 *)(lVar6 + 0x42a)), cVar5 != '\0')) {
              puStack_230 = (undefined8 *)0x0;
              uStack_228 = 0;
              puStack_220 = (undefined8 *)0x0;
              uStack_218 = 0;
              ppuStack_240 = &puStack_210;
              puStack_210 = (undefined8 *)0x0;
              uStack_208 = 0;
              uStack_200 = 1;
              uStack_1fc = 0;
              FUN_1414e15d0(&uStack_1c0,param_1,&puStack_230);
              FUN_1417aa070(lVar6,uStack_1c0,1,0);
              FUN_141676b60(param_1,lVar6,0);
            }
          }
        }
      }
      else if (cVar5 == '\x05') {
        lStack_1f8 = 0;
        uStack_1f0 = 0;
        lStack_1e8 = 0;
        uStack_1e0 = 0;
        lStack_1d8 = 0;
        uStack_1d0 = 0;
        uStack_1c8 = 1;
        uStack_1c4 = 0;
        puStack_230 = (undefined8 *)0x0;
        uStack_228 = 0;
        puStack_220 = (undefined8 *)0x0;
        uStack_218 = 0;
        ppuStack_240 = &puStack_210;
        puStack_210 = (undefined8 *)0x0;
        uStack_208 = 0;
        uStack_200 = 1;
        uStack_1fc = 0;
        FUN_1414e15d0(&uStack_1c0,param_1,&puStack_230);
        plVar13 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
        plVar11 = plVar13 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
        for (; plVar13 != plVar11; plVar13 = plVar13 + 1) {
          lVar6 = *plVar13;
          if (lVar6 != 0) {
            lVar10 = FUN_141aef960();
            if ((*(int *)(lVar10 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar10 + 0x38) * 8) == lVar10 + 0x30)) {
              FUN_1417aa070(lVar6,uStack_1c0,CONCAT71((int7)((ulonglong)(lVar10 + 0x30) >> 8),1),0);
              FUN_141676b60(param_1,lVar6,0);
            }
          }
        }
      }
      else if (cVar5 == '\x06') {
        lStack_f8 = 0;
        uStack_f0 = 0;
        lStack_d8 = 0;
        uStack_d0 = 0;
        uStack_cc = 0x80;
        uStack_c8 = 0xffffffff;
        iStack_c4 = 0;
        puStack_b8 = (undefined1 *)0x0;
        iStack_b0 = 0;
        plVar13 = *(longlong **)(lVar6 + 0x238);
        plVar11 = plVar13 + *(int *)(lVar6 + 0x240);
        for (; plVar13 != plVar11; plVar13 = plVar13 + 1) {
          lVar6 = *plVar13;
          if (lVar6 != 0) {
            lVar10 = FUN_141aef960();
            if ((*(int *)(lVar10 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar10 + 0x38) * 8) == lVar10 + 0x30)) {
              if ((int)uStack_f0 != iStack_c4) {
                puVar12 = auStack_c0;
                if (puStack_b8 != (undefined1 *)0x0) {
                  puVar12 = puStack_b8;
                }
                for (iVar19 = *(int *)(puVar12 +
                                      ((longlong)(iStack_b0 + -1) &
                                      (ulonglong)*(byte *)(lVar6 + 0x42a)) * 4); iVar19 != -1;
                    iVar19 = *(int *)(lStack_f8 + 0xc + (longlong)iVar19 * 0x14)) {
                  if (*(byte *)(lStack_f8 + (longlong)iVar19 * 0x14) == *(byte *)(lVar6 + 0x42a))
                  goto code_r0x00014167ee6c;
                }
              }
              iVar19 = -1;
code_r0x00014167ee6c:
              if (iVar19 == -1) {
                lStack_1f8 = 0;
                uStack_1f0 = 0;
                lStack_1e8 = 0;
                uStack_1e0 = 0;
                lStack_1d8 = 0;
                uStack_1d0 = 0;
                uStack_1c8 = 1;
                uStack_1c4 = 0;
                puStack_230 = (undefined8 *)0x0;
                uStack_228 = 0;
                puStack_220 = (undefined8 *)0x0;
                uStack_218 = 0;
                ppuStack_240 = &puStack_210;
                puStack_210 = (undefined8 *)0x0;
                uStack_208 = 0;
                uStack_200 = 1;
                uStack_1fc = 0;
                uVar7 = FUN_1414e15d0(&uStack_1c0,param_1,&puStack_230);
                FUN_140e77220(&lStack_f8,lVar6 + 0x42a,uVar7);
              }
              if ((int)uStack_f0 != iStack_c4) {
                puVar12 = auStack_c0;
                if (puStack_b8 != (undefined1 *)0x0) {
                  puVar12 = puStack_b8;
                }
                iVar19 = *(int *)(puVar12 +
                                 ((longlong)(iStack_b0 + -1) & (ulonglong)*(byte *)(lVar6 + 0x42a))
                                 * 4);
                while (iVar19 != -1) {
                  lVar10 = (longlong)iVar19;
                  if (*(byte *)(lStack_f8 + lVar10 * 0x14) == *(byte *)(lVar6 + 0x42a)) {
                    lVar10 = lStack_f8 + lVar10 * 0x14;
                    goto code_r0x00014167ef7f;
                  }
                  iVar19 = *(int *)(lStack_f8 + 0xc + lVar10 * 0x14);
                }
              }
              lVar10 = 0;
code_r0x00014167ef7f:
              FUN_1417aa070(lVar6,*(undefined8 *)(lVar10 + 4),1,0);
              FUN_141676b60(param_1,lVar6,0);
            }
          }
        }
        iStack_b0 = 0;
        if (puStack_b8 != (undefined1 *)0x0) {
          FUN_141ca4720();
        }
        uVar4 = uStack_f0 >> 0x20;
        uStack_f0 = uStack_f0 & 0xffffffff00000000;
        if ((int)uVar4 != 0) {
          FUN_1408648c0(&lStack_f8,0);
        }
        uStack_c8 = 0xffffffff;
        iStack_c4 = 0;
        uStack_d0 = 0;
        if (0x80 < uStack_cc) {
          uStack_cc = 0x80;
          FUN_140812ac0(auStack_e8,0);
        }
        if (lStack_d8 != 0) {
          FUN_141ca4720();
        }
        if (lStack_f8 != 0) {
          FUN_141ca4720();
        }
      }
      else if (cVar5 == '\a') {
        lStack_1f8 = 0;
        uStack_1f0 = 0;
        lStack_1e8 = 0;
        uStack_1e0 = 0;
        lStack_1d8 = 0;
        iVar20 = 0;
        uStack_1d0 = 0;
        iVar19 = 0;
        uStack_1c8 = 0;
        uStack_1c4 = 0;
        plStack_1a0 = (longlong *)0x0;
        uStack_198 = 0;
        uVar7 = FUN_141d8d130(lVar6 + 0x36c,alStack_160);
        FUN_141c50220(uVar7,&plStack_1a0,&UNK_1445a0c2c,1);
        if (alStack_160[0] != 0) {
          FUN_141ca4720();
        }
        plVar11 = plStack_1a0 + (longlong)(int)uStack_198 * 2;
        iVar18 = 0;
        if (plStack_1a0 != plVar11) {
          plVar13 = plStack_1a0;
          lVar6 = lStack_1d8;
          do {
            if ((int)plVar13[1] == 0) {
              puVar15 = &UNK_1444f7a80;
            }
            else {
              puVar15 = (undefined *)*plVar13;
            }
            FUN_141d7e0a0(&pppuStack_1a8,puVar15,1);
            lVar10 = (longlong)iVar20;
            iVar18 = iVar20 + 1;
            uStack_1d0 = CONCAT44(uStack_1d0._4_4_,iVar18);
            if (iVar19 < iVar18) {
              FUN_1408133f0(&lStack_1d8,iVar20);
              lVar6 = lStack_1d8;
              iVar18 = (int)uStack_1d0;
              iVar19 = uStack_1d0._4_4_;
            }
            iVar20 = iVar18;
            *(undefined8 ****)(lVar6 + lVar10 * 8) = pppuStack_1a8;
            plVar13 = plVar13 + 2;
          } while (plVar13 != plVar11);
          iVar18 = (int)uStack_1e0;
        }
        lVar6 = lStack_1f8;
        pppuVar9 = *(undefined8 ****)(*(longlong *)(param_1 + 0x118) + 0x238);
        pppuStack_1a8 = pppuVar9 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
        if (pppuVar9 != pppuStack_1a8) {
          do {
            ppuVar17 = *pppuVar9;
            if (ppuVar17 == (undefined8 **)0x0) {
code_r0x00014167eb9f:
              ppuVar17 = (undefined8 **)0x0;
            }
            else {
              lVar10 = FUN_141aef960();
              if ((*(int *)(ppuVar17[2] + 7) < *(int *)(lVar10 + 0x38)) ||
                 (*(longlong *)(ppuVar17[2][6] + (longlong)*(int *)(lVar10 + 0x38) * 8) !=
                  lVar10 + 0x30)) goto code_r0x00014167eb9f;
            }
            if (ppuVar17 != (undefined8 **)0x0) {
              ppuStack_240 = &puStack_230;
              ppuStack_1b8 = &puStack_230;
              puStack_230 = (undefined8 *)0x0;
              lVar10 = (longlong)(int)uStack_1f0;
              uStack_228 = CONCAT44(uStack_228._4_4_,(int)uStack_1f0);
              if ((int)uStack_1f0 == 0) {
                uStack_228 = uStack_1f0 & 0xffffffff;
              }
              else {
                FUN_140863300(&puStack_230,uStack_1f0 & 0xffffffff,0);
                func_0x0001443f7454(puStack_230,lVar6,lVar10 << 3);
              }
              ppuStack_1b8 = &puStack_220;
              puStack_220 = (undefined8 *)0x0;
              uStack_218 = CONCAT44(uStack_218._4_4_,iVar18);
              if (iVar18 == 0) {
                uStack_218 = 0;
              }
              else {
                FUN_140863300(&puStack_220,iVar18,0);
                func_0x0001443f7454(puStack_220,lStack_1e8,(longlong)iVar18 << 3);
              }
              ppuStack_1b8 = &puStack_210;
              puStack_210 = (undefined8 *)0x0;
              uStack_208 = CONCAT44(uStack_208._4_4_,iVar20);
              if (iVar20 == 0) {
                uStack_208 = 0;
              }
              else {
                FUN_140863300(&puStack_210,iVar20,0);
                func_0x0001443f7454(puStack_210,lStack_1d8,(longlong)iVar20 << 3);
              }
              uStack_200 = uStack_1c8;
              uStack_1fc = uStack_1c4;
              FUN_1414e15d0(&uStack_1c0,param_1,&puStack_230);
              FUN_1417aa070(ppuVar17,uStack_1c0,1,0);
              FUN_141676b60(param_1,ppuVar17);
            }
            pppuVar9 = pppuVar9 + 1;
          } while (pppuVar9 != pppuStack_1a8);
        }
        plVar11 = plStack_1a0;
        for (iVar19 = (int)uStack_198; iVar19 != 0; iVar19 = iVar19 + -1) {
          if (*plVar11 != 0) {
            FUN_141ca4720();
          }
          plVar11 = plVar11 + 2;
        }
        if (plStack_1a0 != (longlong *)0x0) {
          FUN_141ca4720(plStack_1a0);
        }
        if (lStack_1d8 != 0) {
          FUN_141ca4720(lStack_1d8);
        }
        if (lStack_1e8 != 0) {
          FUN_141ca4720(lStack_1e8);
        }
        if (lVar6 != 0) {
          FUN_141ca4720(lVar6);
        }
      }
    }
  }
  else if (*(char *)(param_1 + 0x1f8) == '\x14') {
    plVar13 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
    plVar11 = plVar13 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
    for (; plVar13 != plVar11; plVar13 = plVar13 + 1) {
      lVar6 = *plVar13;
      if (lVar6 == 0) {
code_r0x00014167f2a7:
        lVar10 = 0;
      }
      else {
        cVar5 = FUN_14165bc30(lVar6);
        lVar10 = lVar6;
        if (cVar5 == '\0') goto code_r0x00014167f2a7;
      }
      if (((*(byte *)(lVar6 + 0x22a) & 8) != 0) && (lVar10 != 0)) {
        FUN_141af1a70(lVar10,*(undefined1 *)(lVar10 + 0x5ed));
      }
    }
  }
  FUN_1443f1b00(uStack_48 ^ (ulonglong)auStack_278);
  return;
}


