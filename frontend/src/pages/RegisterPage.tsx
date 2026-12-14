import { useState, FormEvent } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { useAuth } from '../hooks/useAuth';
import Card from '../components/Card';
import Input from '../components/Input';
import Button from '../components/Button';

export default function RegisterPage() {
  const navigate = useNavigate();
  const { register, isAuthenticated } = useAuth();

  const [displayName, setDisplayName] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  if (isAuthenticated) {
    navigate('/dashboard', { replace: true });
    return null;
  }

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError(null);

    if (!displayName.trim()) {
      setError('Display name is required');
      return;
    }
    if (!email.trim()) {
      setError('Email is required');
      return;
    }
    if (!password) {
      setError('Password is required');
      return;
    }
    if (password.length < 8) {
      setError('Password must be at least 8 characters');
      return;
    }
    if (password !== confirmPassword) {
      setError('Passwords do not match');
      return;
    }

    setLoading(true);
    const err = await register(email.trim(), password, displayName.trim());
    setLoading(false);
    if (err) {
      setError(err);
    } else {
      navigate('/dashboard', { replace: true });
    }
  };

  return (
    <div className="max-w-md mx-auto px-4 py-12 sm:py-20">
      <Card padding="xl" border="gold" shadow="stage">
        <div className="text-center mb-8">
          <span className="text-4xl mb-2 block" aria-hidden="true">🦎</span>
          <h1 className="font-display text-2xl text-cream">Join the hoard</h1>
          <p className="text-sm text-silver mt-1">Create your goblin account</p>
        </div>

        <form onSubmit={handleSubmit} className="space-y-5">
          <Input
            label="Display Name"
            value={displayName}
            onChange={(e) => { setDisplayName(e.target.value); setError(null); }}
            placeholder="Goblin King"
            required
            autoComplete="name"
          />

          <Input
            label="Email"
            type="email"
            value={email}
            onChange={(e) => { setEmail(e.target.value); setError(null); }}
            placeholder="you@example.com"
            required
            autoComplete="email"
          />

          <Input
            label="Password"
            type="password"
            value={password}
            onChange={(e) => { setPassword(e.target.value); setError(null); }}
            placeholder="At least 8 characters"
            required
            autoComplete="new-password"
          />

          <Input
            label="Confirm Password"
            type="password"
            value={confirmPassword}
            onChange={(e) => { setConfirmPassword(e.target.value); setError(null); }}
            placeholder="Repeat your password"
            required
            autoComplete="new-password"
          />

          {error && (
            <div className="p-3 rounded-xl bg-ruby/10 border border-ruby/20 text-sm text-crimson">
              {error}
            </div>
          )}

          <Button
            variant="primary"
            type="submit"
            loading={loading}
            className="w-full"
          >
            Create Account
          </Button>
        </form>

        <p className="text-sm text-silver-dim text-center mt-6">
          Already have an account?{' '}
          <Link to="/login" className="text-gold hover:text-gold-bright transition-colors">
            Sign in
          </Link>
        </p>
      </Card>
    </div>
  );
}
