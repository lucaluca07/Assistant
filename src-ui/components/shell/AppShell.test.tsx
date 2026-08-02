import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { AppShell } from './AppShell';

describe('AppShell', () => {
  it('switches between NGA and trading without unmounting global settings access', () => {
    render(<AppShell nga={<div>NGA content</div>} trading={<div>Trading content</div>} />);
    expect(screen.getByText('NGA content')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: '交易助手' }));
    expect(screen.getByText('Trading content')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: '设置' })).toBeInTheDocument();
  });
});
