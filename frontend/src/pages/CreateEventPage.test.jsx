import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { BrowserRouter } from 'react-router-dom';
import CreateEventPage from './CreateEventPage';
import { AppStateProvider } from '../hooks/useAppState';

// Mock the createEvent API
vi.mock('../api', async () => {
  const actual = await vi.importActual('../api');
  return {
    ...actual,
    createEvent: vi.fn(),
  };
});

import { createEvent } from '../api';

describe('CreateEventPage', () => {
  afterEach(() => {
    vi.clearAllMocks();
  });

  function renderPage() {
    return render(
      <BrowserRouter>
        <AppStateProvider>
          <CreateEventPage />
        </AppStateProvider>
      </BrowserRouter>
    );
  }

  async function fillSchedule() {
    const startDateInput = screen.getByLabelText(/start date/i);
    const endDateInput = screen.getByLabelText(/end date/i);
    fireEvent.change(startDateInput, { target: { value: '2024-08-01' } });
    fireEvent.change(endDateInput, { target: { value: '2024-08-03' } });
  }

  it('renders the single-page form', () => {
    renderPage();
    expect(screen.getByText(/set the window/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/event title/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/description/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/start date/i)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /create event/i })).toBeInTheDocument();
  });

  it('validation: shows error when title is empty', async () => {
    renderPage();
    const createBtn = screen.getByRole('button', { name: /create event/i });
    await userEvent.click(createBtn);
    expect(await screen.findByText(/event title is required/i)).toBeInTheDocument();
  });

  it('validation: shows error when title is too short', async () => {
    renderPage();
    const titleInput = screen.getByLabelText(/event title/i);
    await userEvent.type(titleInput, 'A');
    const createBtn = screen.getByRole('button', { name: /create event/i });
    await userEvent.click(createBtn);
    expect(await screen.findByText(/title must be at least 2 characters/i)).toBeInTheDocument();
  });

  it('shows validation errors for schedule fields', async () => {
    renderPage();
    const titleInput = screen.getByLabelText(/event title/i);
    await userEvent.type(titleInput, 'Dragon Raid');

    const createBtn = screen.getByRole('button', { name: /create event/i });
    await userEvent.click(createBtn);

    expect(await screen.findByText(/start date is required/i)).toBeInTheDocument();
    expect(await screen.findByText(/end date is required/i)).toBeInTheDocument();
  });

  it('shows the derived slot count as the schedule changes', async () => {
    renderPage();
    await fillSchedule();
    // 3 days x 9 hours / 30-min slots
    expect(await screen.findByText(/54 slots over 3 days/i)).toBeInTheDocument();
  });

  it('filters duration options to multiples of the slot size', async () => {
    renderPage();
    const durationSelect = screen.getByLabelText(/event length/i);
    expect(within(durationSelect).getAllByRole('option')).toHaveLength(3);

    await userEvent.click(screen.getByRole('radio', { name: '60 min' }));

    const options = within(durationSelect).getAllByRole('option');
    expect(options).toHaveLength(1);
    expect(options[0]).toHaveTextContent('1 hr');
  });

  it('disables auto-finalize until a deadline exists', () => {
    renderPage();
    expect(screen.getByLabelText(/auto-finalize/i)).toBeDisabled();
  });

  it('submits the form and navigates on success', async () => {
    createEvent.mockResolvedValue({
      ok: true,
      data: { hostToken: 'host_abc123' },
      error: null,
    });

    renderPage();
    const titleInput = screen.getByLabelText(/event title/i);
    await userEvent.type(titleInput, 'Dragon Raid');
    await fillSchedule();

    const createBtn = screen.getByRole('button', { name: /create event/i });
    await userEvent.click(createBtn);

    await waitFor(() => {
      expect(createEvent).toHaveBeenCalledTimes(1);
      expect(createEvent).toHaveBeenCalledWith(
        expect.objectContaining({
          title: 'Dragon Raid',
          startDate: '2024-08-01',
          endDate: '2024-08-03',
          timezone: expect.any(String),
          slotMinutes: 30,
          durationMinutes: 60,
          dailyStartTime: '09:00',
          dailyEndTime: '18:00',
          resultsVisibility: 'aggregate_public',
        })
      );
    });
  });

  it('shows error message when API fails', async () => {
    createEvent.mockResolvedValue({
      ok: false,
      error: { message: 'Server exploded' },
    });

    renderPage();
    const titleInput = screen.getByLabelText(/event title/i);
    await userEvent.type(titleInput, 'Dragon Raid');
    await fillSchedule();

    const createBtn = screen.getByRole('button', { name: /create event/i });
    await userEvent.click(createBtn);

    expect(await screen.findByText(/server exploded/i)).toBeInTheDocument();
  });
});
